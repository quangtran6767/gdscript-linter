#![allow(clippy::unwrap_used)]

use gdguard::linter::api::{Config, RuleLevel, RuleSetting, lint_source};
use gdguard::linter::diagnostic::Diagnostic;
use std::path::Path;

fn private_access(source: &str) -> Vec<Diagnostic> {
    let diagnostics = lint_source(Path::new("counter.gd"), source, &Config::default())
        .unwrap()
        .diagnostics;
    assert!(diagnostics.iter().all(|issue| issue.rule != "parse-error"));
    diagnostics
        .into_iter()
        .filter(|issue| issue.rule == "private-access")
        .collect()
}

#[test]
fn same_class_factory_can_write_another_instances_private_member() {
    let source = "class_name Counter\nextends RefCounted\n\nvar _count: int = 0\n\n\nstatic func starting_at(value: int) -> Counter:\n\tvar counter: Counter = Counter.new()\n\tcounter._count = value\n\treturn counter\n\n\nfunc get_count() -> int:\n\treturn _count\n";
    assert!(private_access(source).is_empty());
}

#[test]
fn same_class_parameters_members_and_parentheses_allow_private_reads_and_calls() {
    let source = "class_name Counter\nvar peer: Counter\nvar _count: int = 0\nfunc _read() -> int:\n\treturn _count\nfunc equals(other: Counter) -> bool:\n\treturn other._read() == (peer)._count\n";
    assert!(private_access(source).is_empty());
}

#[test]
fn inner_classes_allow_only_their_own_typed_instances() {
    let source = "class_name Counter\nclass Item:\n\tvar _count: int = 0\n\tfunc equals(other: Item, qualified: Counter.Item, outer: Counter) -> bool:\n\t\tprint(outer._count)\n\t\treturn other._count == qualified._count\nvar _count: int = 0\nfunc inspect(item: Item) -> void:\n\tprint(item._count)\n";
    let issues = private_access(source);
    assert_eq!(issues.len(), 2, "{issues:#?}");
    assert_eq!(issues[0].span.start.line, 5);
    assert_eq!(issues[1].span.start.line, 9);
}

#[test]
fn shadowed_receiver_and_same_named_nested_class_do_not_exempt_external_access() {
    let source = "class_name Counter\nvar peer: Counter\nfunc inspect(peer: Other) -> void:\n\tprint(peer._count)\nclass Other:\n\tclass Counter:\n\t\tvar _count: int = 0\n\tfunc inspect(peer: Counter) -> void:\n\t\tprint(peer._count)\n";
    let issues = private_access(source);
    assert_eq!(issues.len(), 2, "{issues:#?}");
}

#[test]
fn untyped_and_other_class_receivers_still_report_private_reads_and_calls() {
    let source = "class_name Counter\nfunc inspect(other: Other, unknown: Variant) -> void:\n\tprint(other._count)\n\tother._read()\n\tprint(unknown._count)\n\tunknown._read()\n";
    let issues = private_access(source);
    assert_eq!(issues.len(), 4, "{issues:#?}");
}

#[test]
fn receiver_in_a_shadowing_initializer_still_refers_to_the_outer_binding() {
    let source = "class_name Counter\nvar peer: Counter\nvar _other: Other\nfunc inspect() -> void:\n\tvar peer: Other = peer._other\n\tprint(peer._count)\n";
    let issues = private_access(source);
    assert_eq!(issues.len(), 1, "{issues:#?}");
    assert_eq!(issues[0].span.start.line, 6);
}

#[test]
fn same_class_exemption_works_when_only_private_access_is_enabled() {
    let mut config = Config::default();
    for rule in gdguard::linter::rules::ALL_RULES {
        if rule.name != "private-access" {
            config.rules.insert(
                rule.name.to_string(),
                RuleSetting {
                    level: Some(RuleLevel::Off),
                    ..RuleSetting::default()
                },
            );
        }
    }
    let source = "class_name Counter\nvar _count: int = 0\nfunc equals(other: Counter) -> bool:\n\treturn other._count == self._count\n";
    let diagnostics = lint_source(Path::new("counter.gd"), source, &config)
        .unwrap()
        .diagnostics;
    assert!(diagnostics.is_empty(), "{diagnostics:#?}");
}
