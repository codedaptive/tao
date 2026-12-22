// codechi:test zut

use super::test_json::to_json;
use super::{Engine, Finding, Kind, RelPath, RuleOutcome, Severity};

fn one_finding(line: Option<u32>) -> RuleOutcome {
    RuleOutcome::Findings(vec![Finding {
        rule: "no-bool".to_string(),
        engine: Engine::AstGrep,
        kind: Kind::Quality,
        severity: Severity::Warning,
        owner: None,
        path: RelPath::new("src/a.rs"),
        line,
        col: None,
        what: "stored Bool".to_string(),
        fix: "Store a bitmap field.".to_string(),
        library: None,
        sample: None,
    }])
}

fn not_available() -> RuleOutcome {
    RuleOutcome::NotAvailable {
        rule: "no-bool".to_string(),
        engine: Engine::AstGrep,
        why: "ast-grep is not installed".to_string(),
    }
}

fn failed(code: Option<i32>) -> RuleOutcome {
    RuleOutcome::Failed { rule: "lint".to_string(), engine: Engine::Clippy, code, stderr: "bad \"args\"".to_string() }
}

#[test]
fn findings_serializes_as_a_findings_tag_over_the_list() {
    for (line, expected) in [
        (Some(7), r#"{"findings":[{"rule":"no-bool","engine":"ast-grep","kind":"quality","severity":"warning","path":"src/a.rs","line":7,"what":"stored Bool","fix":"Store a bitmap field.","library":null,"sample":null}]}"#),
        (None, r#"{"findings":[{"rule":"no-bool","engine":"ast-grep","kind":"quality","severity":"warning","path":"src/a.rs","line":null,"what":"stored Bool","fix":"Store a bitmap field.","library":null,"sample":null}]}"#),
    ] {
        assert_eq!(to_json(&one_finding(line)), expected, "line {line:?}");
    }
}

#[test]
fn no_findings_serializes_as_an_empty_list() {
    assert_eq!(to_json(&RuleOutcome::Findings(Vec::new())), r#"{"findings":[]}"#);
}

#[test]
fn not_available_serializes_with_its_snake_case_tag() {
    assert_eq!(
        to_json(&not_available()),
        r#"{"not_available":{"rule":"no-bool","engine":"ast-grep","why":"ast-grep is not installed"}}"#
    );
}

#[test]
fn failed_with_an_exit_code_serializes_the_number() {
    assert_eq!(
        to_json(&failed(Some(2))),
        r#"{"failed":{"rule":"lint","engine":"clippy","code":2,"stderr":"bad \"args\""}}"#
    );
}

#[test]
fn failed_without_an_exit_code_serializes_code_as_null() {
    assert_eq!(
        to_json(&failed(None)),
        r#"{"failed":{"rule":"lint","engine":"clippy","code":null,"stderr":"bad \"args\""}}"#
    );
}

#[test]
fn every_variant_reads_back_equal_through_toml() {
    for outcome in [one_finding(Some(7)), one_finding(None), RuleOutcome::Findings(Vec::new()), not_available(), failed(Some(2)), failed(None)] {
        let text = toml::to_string(&outcome).unwrap();
        let read: RuleOutcome = toml::from_str(&text).unwrap_or_else(|e| panic!("{e}\n{text}"));
        assert_eq!(read, outcome, "{text}");
    }
}
