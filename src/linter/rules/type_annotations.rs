//! Checks annotation presence, without inferring or inventing types.

use super::Rule;
use super::godot_collection_api::{CollectionResult, ENGINE_BASES, ENGINE_SINGLETONS, METHODS};
use super::receiver_types::{strip_parentheses, text};
use crate::linter::diagnostic::{Diagnostic, FileContext, Severity, Span};
use crate::semantic::SymbolKind;
use tree_sitter::Node;

pub const RULE_ID: &str = "type-annotations";

pub struct TypeAnnotationsRule {
    pub allow_inferred: bool,
}

impl Rule for TypeAnnotationsRule {
    fn check_context(&mut self, context: &FileContext, diagnostics: &mut Vec<Diagnostic>) {
        if crate::linter::first_parse_error(context.tree, context.source).is_some() {
            return;
        }
        let mut cursor = context.tree.walk();
        loop {
            let node = cursor.node();
            match node.kind() {
                "function_definition" | "lambda" => {
                    if node.child_by_field_name("return_type").is_none() {
                        let name = node.child_by_field_name("name");
                        let label = match name {
                            Some(name) => format!("Function '{}'", text(context.source, name)),
                            None => "Lambda".to_string(),
                        };
                        // An anonymous lambda has no name; its `func` token
                        // provides a useful single-line ignore location.
                        let location = name.or_else(|| node.child(0)).unwrap_or(node);
                        report(
                            location,
                            format!("{} needs a return type.", label),
                            "Declare `-> Type`, or `-> void` when no value is returned.",
                            diagnostics,
                        );
                    }
                    if let Some(parameters) = node.child_by_field_name("parameters") {
                        self.check_parameters(parameters, context.source, "Parameter", diagnostics);
                    }
                }
                "signal_statement" => {
                    if let Some(parameters) = node.child_by_field_name("parameters") {
                        self.check_parameters(
                            parameters,
                            context.source,
                            "Signal parameter",
                            diagnostics,
                        );
                    }
                }
                "variable_statement" | "const_statement" => {
                    if !self.has_type(node) {
                        if let Some(name) = node.child_by_field_name("name") {
                            let label = if node.kind() == "const_statement" {
                                "Constant"
                            } else {
                                "Variable"
                            };
                            report(
                                name,
                                format!(
                                    "{} '{}' needs a type annotation.",
                                    label,
                                    text(context.source, name)
                                ),
                                "Declare `: Type`. Set type-annotations.allow_inferred = true to also accept `:=`.",
                                diagnostics,
                            );
                        }
                    }
                }
                "for_statement" => {
                    // Loops have no `:=` syntax: omitting the annotation
                    // requests implicit inference. As with `:=`, Godot
                    // validates the resulting type when inference is allowed.
                    if !self.allow_inferred && node.child_by_field_name("type").is_none() {
                        if let Some(name) = node.child_by_field_name("left") {
                            report(
                                name,
                                format!(
                                    "Loop variable '{}' needs a type annotation.",
                                    text(context.source, name)
                                ),
                                "Declare the element type: `for item: Type in items:`.",
                                diagnostics,
                            );
                        }
                    }
                }
                "type" if !engine_collection_annotation(node, context) => {
                    check_container_types(node, context.source, diagnostics);
                }
                _ => {}
            }
            if cursor.goto_first_child() {
                continue;
            }
            loop {
                if cursor.goto_next_sibling() {
                    break;
                }
                if !cursor.goto_parent() {
                    return;
                }
            }
        }
    }
}

impl TypeAnnotationsRule {
    fn has_type(&self, node: Node) -> bool {
        node.child_by_field_name("type")
            .is_some_and(|annotation| annotation.kind() != "inferred_type" || self.allow_inferred)
    }

    fn check_parameters(
        &self,
        parameters: Node,
        source: &str,
        label: &str,
        diagnostics: &mut Vec<Diagnostic>,
    ) {
        let mut cursor = parameters.walk();
        for mut parameter in parameters.named_children(&mut cursor) {
            if parameter.kind() == "comment" {
                continue;
            }
            if parameter.kind() == "variadic_parameter" {
                let Some(inner) = parameter.named_child(0) else {
                    continue;
                };
                parameter = inner;
            }
            if self.has_type(parameter) {
                continue;
            }
            let name = if parameter.kind() == "identifier" {
                parameter
            } else {
                let Some(name) = parameter.named_child(0) else {
                    continue;
                };
                name
            };
            report(
                name,
                format!(
                    "{} '{}' needs a type annotation.",
                    label,
                    text(source, name)
                ),
                "Declare the parameter as `name: Type`; use an explicit `Variant` for intentional dynamic values.",
                diagnostics,
            );
        }
    }
}

fn engine_collection_annotation(annotation: Node, context: &FileContext) -> bool {
    let annotation_text = text(context.source, annotation);
    let annotation_kind = match annotation_text {
        "Array" => CollectionResult::Array,
        "Dictionary" => CollectionResult::Dictionary,
        _ if annotation_text
            .bytes()
            .filter(|byte| !byte.is_ascii_whitespace())
            .eq(b"Array[Dictionary]".iter().copied()) =>
        {
            CollectionResult::DictionaryArray
        }
        _ => return false,
    };
    let Some(declaration) = annotation.parent() else {
        return false;
    };
    if declaration.child_by_field_name("type") != Some(annotation) {
        return false;
    }
    let Some(value) = declaration
        .child_by_field_name("value")
        .map(strip_parentheses)
    else {
        return false;
    };
    let result = engine_collection_result(value, context);
    result == Some(annotation_kind)
        || (result == Some(CollectionResult::Dynamic)
            && matches!(
                annotation_kind,
                CollectionResult::Array | CollectionResult::Dictionary
            ))
}

fn engine_collection_result(value: Node, context: &FileContext) -> Option<CollectionResult> {
    let model = context.semantic?;
    let source = context.source;
    let first = value.named_child(0)?;
    let scope = model.scope_at(value.start_byte());
    // Use the receiver's lexical identity so user-defined methods (including
    // locals shadowing a singleton) cannot inherit an engine exemption.
    let lookup = |name| {
        model
            .lookup_at(scope, name, value.start_byte())
            .and_then(|id| model.symbol(id))
    };
    let (mut owner, method, needs_static) = match value.kind() {
        "call" if first.kind() == "identifier" => {
            let method = text(source, first);
            if lookup(method).is_some() {
                return None;
            }
            match method {
                // These GDScript functions are outside the extension API.
                "range" => return Some(CollectionResult::Array),
                "str_to_var" | "bytes_to_var" | "bytes_to_var_with_objects" => {
                    return Some(CollectionResult::Dynamic);
                }
                _ => (native_base(value, source)?, method, false),
            }
        }
        "attribute" => {
            let mut cursor = value.walk();
            let mut parts = value
                .named_children(&mut cursor)
                .filter(|child| child.kind() != "comment");
            let receiver = strip_parentheses(parts.next()?);
            let call = parts.next()?;
            if call.kind() != "attribute_call" || parts.next().is_some() {
                return None;
            }
            let method = text(source, call.named_child(0)?);
            let name = text(source, receiver);
            if name == "self" {
                if lookup(method).is_some() {
                    return None;
                }
                (native_base(value, source)?, method, false)
            } else if receiver.kind() == "identifier" {
                if let Some(symbol) = lookup(name) {
                    if !matches!(
                        symbol.kind,
                        SymbolKind::Variable
                            | SymbolKind::Parameter
                            | SymbolKind::Constant
                            | SymbolKind::LoopVariable
                    ) {
                        return None;
                    }
                    let declared = symbol.declared_type.as_deref()?.trim();
                    let owner = match declared.split_once('[') {
                        Some((base, _)) if base.trim_end() == "Array" => "Array",
                        _ => declared,
                    };
                    (owner, method, false)
                } else {
                    (
                        name,
                        method,
                        ENGINE_SINGLETONS.binary_search(&name).is_err(),
                    )
                }
            } else {
                return None;
            }
        }
        _ => return None,
    };

    loop {
        if let Ok(index) =
            METHODS.binary_search_by_key(&(owner, method), |entry| (entry.0, entry.1))
        {
            let (_, _, static_method, result) = METHODS[index];
            return (!needs_static || static_method).then_some(result);
        }
        let index = ENGINE_BASES
            .binary_search_by_key(&owner, |entry| entry.0)
            .ok()?;
        owner = ENGINE_BASES[index].1;
    }
}

fn native_base<'source>(mut node: Node, source: &'source str) -> Option<&'source str> {
    loop {
        let extends = match node.kind() {
            "class_definition" => node.child_by_field_name("extends"),
            "source" => {
                let mut cursor = node.walk();
                node.named_children(&mut cursor)
                    .find_map(|child| match child.kind() {
                        "class_name_statement" => child.child_by_field_name("extends"),
                        "extends_statement" => Some(child),
                        _ => None,
                    })
            }
            _ => {
                node = node.parent()?;
                continue;
            }
        };
        return match extends {
            Some(extends) => {
                let mut cursor = extends.walk();
                let base = extends
                    .named_children(&mut cursor)
                    .find(|child| child.kind() == "type")?
                    .named_child(0)?;
                (base.kind() == "identifier").then(|| text(source, base))
            }
            None => Some("RefCounted"),
        };
    }
}

fn check_container_types(node: Node, source: &str, diagnostics: &mut Vec<Diagnostic>) {
    if node.kind() == "attribute" {
        // A project may define a qualified type such as Types.Array.
        return;
    }
    if node.kind() == "identifier" {
        let name = text(source, node);
        if matches!(name, "Array" | "Dictionary") {
            report(
                node,
                format!(
                    "{} needs {}.",
                    name,
                    if name == "Array" {
                        "an element type"
                    } else {
                        "key and value types"
                    }
                ),
                "Use `Array[Type]` or `Dictionary[KeyType, ValueType]`; use `Variant` explicitly for mixed values.",
                diagnostics,
            );
        }
        return;
    }
    if node.kind() == "subscript" {
        // The base is already parameterized; inspect its arguments only.
        if let Some(arguments) = node.child_by_field_name("arguments") {
            let mut cursor = arguments.walk();
            for argument in arguments.named_children(&mut cursor) {
                check_container_types(argument, source, diagnostics);
            }
        }
        return;
    }
    let mut cursor = node.walk();
    for child in node.named_children(&mut cursor) {
        check_container_types(child, source, diagnostics);
    }
}

fn report(node: Node, message: String, help: &str, diagnostics: &mut Vec<Diagnostic>) {
    diagnostics.push(Diagnostic {
        rule: RULE_ID.to_string(),
        check: None,
        severity: Severity::Warning,
        message,
        help: Some(help.to_string()),
        span: Span::from_node(&node),
        fixes: Vec::new(),
    });
}
