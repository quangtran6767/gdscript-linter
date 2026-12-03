pub mod class_name;
pub mod comparison_with_itself;
pub mod constant_name;
pub mod declaration_order;
pub mod duplicate_dictionary_key;
pub mod duplicated_load;
pub mod enum_member_name;
pub mod enum_name;
pub mod fix_helpers;
pub mod function_argument_name;
pub mod function_name;
pub mod godot3_syntax;
mod godot_classes;
mod godot_collection_api;
mod godot_virtuals;
pub mod loop_variable_name;
pub mod max_line_length;
pub mod no_else_return;
pub mod prefer_array_method;
pub mod prefer_is_empty_call;
pub mod prefer_squared_distance;
pub mod prefer_unique_node_name;
pub mod private_access;
pub mod project_rules;
mod receiver_types;
pub mod resource_paths;
pub mod self_assignment;
pub mod semantic_rules;
pub mod signal_name;
pub mod single_line_container_type;
pub mod standalone_expression;
pub mod type_annotations;
pub mod unnecessary_pass;
pub mod unreachable_code;
pub mod unused_argument;
pub mod variable_name;

use crate::linter::LinterConfig;
use crate::linter::diagnostic::Diagnostic;
use crate::node_kind::GDScriptNodeKind;
use tree_sitter::Node;

/// A built-in rule. The linter walks the tree once and calls each rule only on
/// the node kinds it targets. Rules append what they find to `diagnostics`;
/// the pipeline applies ignore comments and sorts afterwards.
pub trait Rule {
    /// Returns the list of node kinds this rule runs on. This is used to only
    /// call this rule on specific nodes. Return an empty list if the rule
    /// doesn't work with individual AST nodes.
    fn get_target_ast_nodes(&self) -> &[GDScriptNodeKind] {
        &[]
    }

    /// This is called once before traversing the AST node tree for rules that
    /// work on source text directly, like checking line length.
    fn check_source(&mut self, _source_code: &str, _diagnostics: &mut Vec<Diagnostic>) {}

    /// Runs once with shared semantic/project data after the syntax visitors.
    fn check_context(
        &mut self,
        _context: &crate::linter::diagnostic::FileContext,
        _diagnostics: &mut Vec<Diagnostic>,
    ) {
    }

    /// Runs once with the analysis shared by all files in the project.
    fn check_project_context(
        &mut self,
        _context: &crate::linter::diagnostic::FileContext,
        _analysis: &crate::project::ProjectAnalysis,
        _diagnostics: &mut Vec<Diagnostic>,
    ) {
    }

    /// The linter calls this function for each node matching the nodes in
    /// get_target_ast_nodes when traversing the AST. This is the main method
    /// rules should use if possible to check for issues.
    fn check_node(&mut self, _node: &Node, _source_code: &str, _diagnostics: &mut Vec<Diagnostic>) {
    }

    /// This is called after traversing the AST for rules that collect data
    /// during traversal and need to process it afterwards. For example,
    /// detecting duplicated loads by collecting all load paths first, then
    /// reporting which ones are duplicated.
    fn finalize(&mut self, _source_code: &str, _diagnostics: &mut Vec<Diagnostic>) {}
}

use class_name::ClassNameRule;
use comparison_with_itself::ComparisonWithItselfRule;
use constant_name::ConstantNameRule;
use duplicated_load::DuplicatedLoadRule;
use enum_member_name::EnumMemberNameRule;
use enum_name::EnumNameRule;
use function_argument_name::FunctionArgumentNameRule;
use function_name::FunctionNameRule;
use loop_variable_name::LoopVariableNameRule;
use max_line_length::MaxLineLengthRule;
use no_else_return::NoElseReturnRule;
use private_access::PrivateAccessRule;
use signal_name::SignalNameRule;
use standalone_expression::StandaloneExpressionRule;
use unnecessary_pass::UnnecessaryPassRule;
use unused_argument::UnusedArgumentRule;
use variable_name::VariableNameRule;

pub struct RuleDefinition {
    pub name: &'static str,
    pub create: fn(&LinterConfig) -> Box<dyn Rule>,
}

/// List of all the rules available in the linter. The linter will only run
/// these plus the ones that have not been disabled in the config.
pub const ALL_RULES: &[RuleDefinition] = &[
    RuleDefinition {
        name: "type-annotations",
        create: |config| {
            Box::new(type_annotations::TypeAnnotationsRule {
                allow_inferred: config.allow_inferred_types,
            })
        },
    },
    RuleDefinition {
        name: "declaration-order",
        create: |_config| Box::new(declaration_order::DeclarationOrderRule),
    },
    RuleDefinition {
        name: "unused-signal",
        create: |_config| Box::new(project_rules::UnusedSignalRule),
    },
    RuleDefinition {
        name: "unknown-member-on-project-class",
        create: |_config| Box::new(project_rules::UnknownMemberRule),
    },
    RuleDefinition {
        name: "duplicate-class-name",
        create: |_config| Box::new(project_rules::DuplicateClassNameRule),
    },
    RuleDefinition {
        name: "missing-class-name",
        create: |_config| Box::new(project_rules::MissingClassNameRule),
    },
    RuleDefinition {
        name: "scene-connection-missing-method",
        create: |_config| Box::new(project_rules::SceneConnectionMissingMethodRule),
    },
    RuleDefinition {
        name: "missing-resource-path",
        create: |_config| Box::new(resource_paths::MissingResourcePathRule),
    },
    RuleDefinition {
        name: "prefer-uid-path",
        create: |_config| Box::new(resource_paths::PreferUidPathRule),
    },
    RuleDefinition {
        name: "self-assignment",
        create: |_config| Box::new(self_assignment::SelfAssignmentRule),
    },
    RuleDefinition {
        name: "unreachable-code",
        create: |_config| Box::new(unreachable_code::UnreachableCodeRule),
    },
    RuleDefinition {
        name: "duplicate-dictionary-key",
        create: |_config| Box::new(duplicate_dictionary_key::DuplicateDictionaryKeyRule),
    },
    RuleDefinition {
        name: "godot3-syntax",
        create: |_config| Box::new(godot3_syntax::Godot3SyntaxRule),
    },
    RuleDefinition {
        name: single_line_container_type::RULE_ID,
        create: |_config| Box::new(single_line_container_type::SingleLineContainerTypeRule),
    },
    RuleDefinition {
        name: prefer_is_empty_call::RULE_ID,
        create: |_config| Box::new(prefer_is_empty_call::PreferIsEmptyCallRule),
    },
    RuleDefinition {
        name: prefer_squared_distance::RULE_ID,
        create: |_config| Box::new(prefer_squared_distance::PreferSquaredDistanceRule),
    },
    RuleDefinition {
        name: prefer_array_method::RULE_ID,
        create: |_config| Box::new(prefer_array_method::PreferArrayMethodRule),
    },
    RuleDefinition {
        name: prefer_unique_node_name::RULE_ID,
        create: |_config| Box::new(prefer_unique_node_name::PreferUniqueNodeNameRule),
    },
    RuleDefinition {
        name: "unused-variable",
        create: |_config| {
            Box::new(semantic_rules::SemanticRule {
                id: "unused-variable",
            })
        },
    },
    RuleDefinition {
        name: "unused-private-function",
        create: |_config| {
            Box::new(semantic_rules::SemanticRule {
                id: "unused-private-function",
            })
        },
    },
    RuleDefinition {
        name: "shadowed-variable",
        create: |_config| {
            Box::new(semantic_rules::SemanticRule {
                id: "shadowed-variable",
            })
        },
    },
    RuleDefinition {
        name: "unused-local-signal",
        create: |_config| {
            Box::new(semantic_rules::SemanticRule {
                id: "unused-local-signal",
            })
        },
    },
    RuleDefinition {
        name: "assigned-but-never-read",
        create: |_config| {
            Box::new(semantic_rules::SemanticRule {
                id: "assigned-but-never-read",
            })
        },
    },
    RuleDefinition {
        name: "duplicated-load",
        create: |_config| {
            Box::new(DuplicatedLoadRule {
                load_paths: std::collections::HashMap::new(),
            })
        },
    },
    RuleDefinition {
        name: "standalone-expression",
        create: |_config| Box::new(StandaloneExpressionRule),
    },
    RuleDefinition {
        name: "unnecessary-pass",
        create: |_config| Box::new(UnnecessaryPassRule),
    },
    RuleDefinition {
        name: "unused-argument",
        create: |_config| Box::new(UnusedArgumentRule),
    },
    RuleDefinition {
        name: "comparison-with-itself",
        create: |_config| Box::new(ComparisonWithItselfRule),
    },
    RuleDefinition {
        name: "private-access",
        create: |_config| Box::new(PrivateAccessRule),
    },
    RuleDefinition {
        name: "max-line-length",
        create: |config| Box::new(MaxLineLengthRule::new(config)),
    },
    RuleDefinition {
        name: "no-else-return",
        create: |_config| Box::new(NoElseReturnRule),
    },
    RuleDefinition {
        name: "function-name",
        create: |_config| Box::new(FunctionNameRule),
    },
    RuleDefinition {
        name: "class-name",
        create: |_config| Box::new(ClassNameRule),
    },
    RuleDefinition {
        name: "signal-name",
        create: |_config| Box::new(SignalNameRule),
    },
    RuleDefinition {
        name: "variable-name",
        create: |_config| Box::new(VariableNameRule),
    },
    RuleDefinition {
        name: "function-argument-name",
        create: |_config| Box::new(FunctionArgumentNameRule),
    },
    RuleDefinition {
        name: "loop-variable-name",
        create: |_config| Box::new(LoopVariableNameRule),
    },
    RuleDefinition {
        name: "enum-name",
        create: |_config| Box::new(EnumNameRule),
    },
    RuleDefinition {
        name: "enum-member-name",
        create: |_config| Box::new(EnumMemberNameRule),
    },
    RuleDefinition {
        name: "constant-name",
        create: |_config| Box::new(ConstantNameRule),
    },
];

pub const SEMANTIC_RULE_IDS: &[&str] = &[
    "type-annotations",
    "private-access",
    "unused-signal",
    "unknown-member-on-project-class",
    "unused-variable",
    "unused-private-function",
    "shadowed-variable",
    "unused-local-signal",
    "assigned-but-never-read",
    "self-assignment",
    "prefer-is-empty-call",
    "prefer-squared-distance",
    "prefer-array-method",
];
pub fn semantic_rules_enabled(config: &LinterConfig) -> bool {
    for id in SEMANTIC_RULE_IDS {
        if !config.disabled_rules.contains(*id)
            && !config
                .disabled_rules
                .contains(super::rule_groups::rule_id(id))
        {
            return true;
        }
    }
    false
}
