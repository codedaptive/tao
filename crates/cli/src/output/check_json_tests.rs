// codechi:test zut
use super::check_json::check_json;
use report::{Counts, Report};
use rules::{Engine, Finding, Kind, RelPath, Severity};

fn report(base: Option<report::Oid>) -> Report {
    Report {
        findings: vec![Finding::new(
            "no-print",
            (Engine::Ruff, Kind::Quality, Severity::Error),
            RelPath::new("a.py"),
            7,
            Some(3),
            "print found",
            "use logging",
        )],
        base,
        counts: Counts { findings: 1, errors: 1, quality: 1, ..Default::default() },
        ..Default::default()
    }
}

fn assert_required_keys(value: &serde_json::Value) {
    let keys = [
        "base_mode", "expired", "unverified", "approvals", "settings_silenced", "skipped",
        "findings", "silenced", "exceptions_in_force", "not_available", "failed", "covers_nothing", "not_applicable",
        "date", "silenced_by_rule", "engines", "counts", "exit", "next",
    ];
    for key in keys {
        assert!(value.get(key).is_some(), "missing {key}");
    }
}

#[test]
fn without_a_base_required_fields_are_present_and_base_is_absent() {
    let value = check_json(&report(None), 1, "fix them");
    assert_required_keys(&value);
    assert_eq!(value["base_mode"], serde_json::Value::Null);
    assert!(value.get("record").is_none());
    assert!(value.get("base").is_none());
}

#[test]
fn with_a_base_required_fields_include_its_hex_text() {
    let oid = report::Oid::parse("0123456789abcdef0123456789abcdef01234567");
    for (mode, expected) in [(report::BaseMode::Compare, "compare"), (report::BaseMode::AddedLines, "added_lines")] {
        let value = check_json(&Report { base_mode: Some(mode), ..report(oid.clone()) }, 1, "fix them");
        assert_required_keys(&value);
        assert_eq!(value["base"], "0123456789abcdef0123456789abcdef01234567", "{expected}");
        assert_eq!(value["base_mode"], expected, "{expected}");
    }
}

#[test]
fn exit_and_next_carry_the_values_given() {
    let value = check_json(&report(None), 3, "install swiftlint (or run without those rules)");
    assert_eq!(value["exit"], 3);
    assert_eq!(value["next"], "install swiftlint (or run without those rules)");
}

#[test]
fn a_findings_fields_come_through() {
    let value = check_json(&report(None), 1, "fix them");
    let f = &value["findings"][0];
    assert_eq!(f["rule"], "no-print");
    assert_eq!(f["path"], "a.py");
    assert_eq!(f["line"], 7);
    assert_eq!(f["fix"], "use logging");
}
