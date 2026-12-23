// codechi:test zut

use super::{Loosening, LooseningKind, loosened};
use crate::{Approvals, ApprovalsBy, Engine, Exception, Kit, Kind, Rule, RuleFile, Severity};
use std::path::PathBuf;

fn rule(id: &str, position: usize) -> Rule {
    Rule { position, ..Rule::new(id, Engine::Ruff, "E1") }
}

fn file(rules: Vec<Rule>, exceptions: Vec<Exception>, baseline: &str) -> RuleFile {
    let mut file = RuleFile::new(PathBuf::from("."));
    file.rules = rules;
    file.exceptions = exceptions;
    file.baseline = vec![baseline.to_string()];
    file
}

fn found(kind: LooseningKind, about: &str, before: Option<&str>, after: Option<&str>) -> Loosening {
    Loosening { kind, about: about.to_string(), before: before.map(String::from), after: after.map(String::from) }
}

#[test]
fn tightened_or_unchanged_files_give_nothing() {
    let empty = file(vec![], vec![], "standard@1");
    let mut inactive = empty.clone();
    inactive.not_applicable_rules.push(Rule { not_applicable: Some("missing limit".into()), ..rule("a", 0) });
    let scoped = Rule { paths: vec!["src/**".into()], ..rule("a", 0) };
    let reason = |text| file(vec![], vec![Exception::new("a", "src/x.py", text, "bob")], "standard@1");
    for (case, before, after) in [
        ("base not applicable", inactive, empty.clone()),
        ("paths cleared", file(vec![scoped], vec![], "standard@1"), file(vec![rule("a", 0)], vec![], "standard@1")),
        ("reason alone", reason("legacy"), reason("generated")),
        ("missing separator", file(vec![], vec![], "broken"), empty.clone()),
        ("nonnumeric version", file(vec![], vec![], "standard@latest"), empty),
    ] {
        assert_eq!(loosened(&before, &after), vec![], "{case}");
    }
    let a = Rule {
        severity: Severity::Warning,
        paths: vec!["src/**".to_string()],
        exclude: vec!["gen/**".to_string()],
        ..rule("a", 0)
    };
    let tighter_a = Rule { severity: Severity::Error, paths: vec!["src/**".to_string(), "lib/**".to_string()], ..rule("a", 0) };
    let base = file(vec![a], vec![Exception::new("a", "src/x.py", "legacy", "bob")], "standard@1");
    let tightened = file(vec![tighter_a, rule("b", 1)], vec![], "standard@2");
    assert_eq!(loosened(&base, &tightened), vec![], "tightened");
    assert_eq!(loosened(&base, &base.clone()), vec![], "unchanged");
    let approved = |by: &str| file(vec![], vec![Exception::new("a", "src/x.py", "legacy", by)], "standard@1");
    assert_eq!(loosened(&approved("Ana <ana@example.com>"), &approved("Bo <bo@example.com>")), vec![], "new approver");
}

#[test]
fn rules_then_exceptions_then_sets_with_rules_by_position() {
    let base = file(vec![rule("x", 1), rule("y", 0)], vec![], "standard@1");
    let mut now = file(vec![Rule { severity: Severity::Warning, ..rule("y", 0) }], vec![], "other@1");
    now.exceptions = vec![Exception::new("y", "src/y.py", "legacy", "bob")];
    let expected = vec![
        found(LooseningKind::SeverityLowered, "y", Some("error"), Some("warning")),
        found(LooseningKind::RuleGone, "x", None, None),
        found(LooseningKind::ExceptionAdded, "y", None, Some("src/y.py")),
        found(LooseningKind::SetDropped, "standard", Some("1"), None),
    ];
    assert_eq!(loosened(&base, &now), expected);
}

#[test]
fn rule_kinds_then_exceptions_then_sets_then_kits_then_approvals() {
    let kit = |paths: &[&str]| Kit {
        name: "core".to_string(),
        paths: paths.iter().map(|path| path.to_string()).collect(),
        owner: None,
        scope: None,
    };
    let mut base = file(vec![rule("y", 0)], vec![], "standard@2");
    base.kits = vec![kit(&["src/**"])];
    base.approvals = Some(Approvals { by: ApprovalsBy::Signature });
    let mut now = file(
        vec![Rule { params: toml::from_str("max_lines = 10").unwrap(), kind: Kind::Security, ..rule("y", 0) }],
        vec![Exception::new("y", "src/y.py", "legacy", "bob")],
        "standard@1",
    );
    now.kits = vec![kit(&["src/**", "gen/**"])];
    now.approvals = Some(Approvals { by: ApprovalsBy::Author });
    let expected = vec![
        found(LooseningKind::ParamsChanged, "y", None, Some("max_lines = 10")),
        found(LooseningKind::KindToSecurity, "y", Some("quality"), Some("security")),
        found(LooseningKind::ExceptionAdded, "y", None, Some("src/y.py")),
        found(LooseningKind::SetOlder, "standard", Some("2"), Some("1")),
        found(LooseningKind::KitChanged, "core", Some("src/**"), Some("src/**, gen/**")),
        found(LooseningKind::ApprovalsWeakened, "approvals", Some("signature"), Some("author")),
    ];
    assert_eq!(loosened(&base, &now), expected);
}
