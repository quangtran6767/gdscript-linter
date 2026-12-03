use crate::linter::diagnostic::{Diagnostic, FileContext, Severity, Span};
use crate::linter::lib::get_node_text;
use crate::linter::rules::Rule;
use crate::linter::rules::receiver_types::{nodes_of_kind, strip_parentheses};
use crate::node_kind::GDScriptNodeKind;
use crate::semantic::{ScopeId, ScopeKind, SemanticModel, SymbolKind};
use std::collections::HashMap;
use tree_sitter::Node;

pub struct PrivateAccessRule;

impl Rule for PrivateAccessRule {
    fn check_context(&mut self, context: &FileContext, diagnostics: &mut Vec<Diagnostic>) {
        let Some(model) = context.semantic else {
            return;
        };
        let mut root_name = None;
        let root = context.tree.root_node();
        for index in 0..root.named_child_count() {
            if let Some(child) = root.named_child(index as u32) {
                if child.kind() == "class_name_statement" {
                    root_name = child
                        .child_by_field_name("name")
                        .map(|name| get_node_text(&name, context.source));
                    break;
                }
            }
        }
        let mut inner_scopes = HashMap::new();
        for scope in model.scopes() {
            if scope.kind == ScopeKind::InnerClass {
                inner_scopes.insert(scope.span.start_byte, scope.id);
            }
        }
        // Reference positions preserve lexical binding, including shadowed
        // parameters and local declarations that are not yet in scope.
        let mut receiver_classes = HashMap::new();
        for symbol in model.symbols() {
            if !matches!(
                symbol.kind,
                SymbolKind::Variable
                    | SymbolKind::Constant
                    | SymbolKind::Parameter
                    | SymbolKind::LoopVariable
            ) {
                continue;
            }
            if let Some(declared_type) = &symbol.declared_type {
                if let Some(class) =
                    local_class_scope(model, declared_type, symbol.scope, root_name, &inner_scopes)
                {
                    for reference in model.references_to(symbol.id) {
                        receiver_classes.insert(reference.span.start_byte, class);
                    }
                }
            }
        }
        for node in nodes_of_kind(context.tree, "attribute") {
            if let Some(receiver) = node.named_child(0) {
                let receiver = strip_parentheses(receiver);
                if receiver.kind() == "identifier" {
                    if let Some(class) = receiver_classes.get(&receiver.start_byte()) {
                        let mut scope = model.scope_at(node.start_byte());
                        while let Some(parent) = model.scopes()[scope.0 as usize].parent {
                            if matches!(
                                model.scopes()[scope.0 as usize].kind,
                                ScopeKind::Class | ScopeKind::InnerClass
                            ) {
                                break;
                            }
                            scope = parent;
                        }
                        if scope == *class {
                            continue;
                        }
                    }
                }
            }
            Self::check_attribute(&node, context.source, diagnostics);
        }
    }
}

impl PrivateAccessRule {
    fn check_attribute(node: &Node, source_code: &str, diagnostics: &mut Vec<Diagnostic>) {
        let mut attr_cursor = node.walk();
        if !attr_cursor.goto_first_child() {
            return;
        }
        let object_node = strip_parentheses(attr_cursor.node());
        let object_name = get_node_text(&object_node, source_code);
        if object_name == "super" || object_name == "self" {
            return;
        }
        // Skip the `.` to reach the accessed member.
        if !(attr_cursor.goto_next_sibling() && attr_cursor.goto_next_sibling()) {
            return;
        }
        let member_node = attr_cursor.node();
        match GDScriptNodeKind::get_kind_from_ast_node(member_node) {
            GDScriptNodeKind::AttributeCall => {
                let Some(method_name_node) = member_node.child(0) else {
                    return;
                };
                let method_name = get_node_text(&method_name_node, source_code);
                if !method_name.starts_with('_') {
                    return;
                }
                diagnostics.push(Diagnostic {
                    check: None,
                    rule: "private-access".to_string(),
                    severity: Severity::Error,
                    message: format!(
                        "Private method '{}' should not be called from outside its class",
                        method_name
                    ),
                    help: Some(
                        "Call a public method instead, or make this one public by removing the leading underscore."
                            .to_string(),
                    ),
                    span: Span::from_node(&method_name_node),
                    fixes: Vec::new(),
                });
            }
            GDScriptNodeKind::Identifier => {
                let variable_name = get_node_text(&member_node, source_code);
                if !variable_name.starts_with('_') {
                    return;
                }
                diagnostics.push(Diagnostic {
                    check: None,
                    rule: "private-access".to_string(),
                    severity: Severity::Error,
                    message: format!(
                        "Private variable '{}' should not be accessed from outside its class",
                        variable_name
                    ),
                    help: Some(
                        "Use a public property or method instead, or make this one public by removing the leading underscore."
                            .to_string(),
                    ),
                    span: Span::from_node(&member_node),
                    fixes: Vec::new(),
                });
            }
            _ => {}
        }
    }
}

/// Resolves only class names declared in this file. Scope identity prevents
/// unrelated nested classes with the same spelling from granting access.
fn local_class_scope(
    model: &SemanticModel,
    type_name: &str,
    scope: ScopeId,
    root_name: Option<&str>,
    inner_scopes: &HashMap<usize, ScopeId>,
) -> Option<ScopeId> {
    let mut names = type_name.split('.');
    let first = names.next()?.trim();
    let mut class = if let Some(id) = model.lookup(scope, first) {
        let symbol = model.symbol(id)?;
        if symbol.kind != SymbolKind::InnerClass {
            return None;
        }
        *inner_scopes.get(&symbol.declaration_span.start_byte)?
    } else if root_name == Some(first) {
        ScopeId(0)
    } else {
        return None;
    };
    for name in names {
        let mut nested = None;
        for id in &model.scopes()[class.0 as usize].symbols {
            let symbol = model.symbol(*id)?;
            if symbol.name == name.trim() && symbol.kind == SymbolKind::InnerClass {
                nested = inner_scopes
                    .get(&symbol.declaration_span.start_byte)
                    .copied();
                break;
            }
        }
        class = nested?;
    }
    Some(class)
}
