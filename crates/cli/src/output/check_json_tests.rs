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
fn every_report_variant_serializes_to_a_value() {
    use report::{
        ApprovalsReport, BaseMode, CoversNothing, EngineVersion, Expired, Failed, NotApplicable, NotAvailable,
        RecordFinding, RuleCount, RuleRecord, RuleState, SettingsSilencer, SettingsSource, Silenced, Skipped,
    };
    use rules::{ApprovalsBy, Engine::*, Exception};

    assert!(serde_json::to_value(&Report::default()).is_ok(), "empty report");
    for (mode, by, source, what, code, expires, version) in [
        (BaseMode::Compare, ApprovalsBy::Author, SettingsSource::Project, None, None, None, None),
        (
            BaseMode::AddedLines,
            ApprovalsBy::Signature,
            SettingsSource::Tao,
            Some("print"),
            Some(2),
            Some(rules::Date::parse("2027-01-01").unwrap()),
            Some("1.0"),
        ),
    ] {
        let oid = report::Oid::parse("0123456789abcdef0123456789abcdef01234567").unwrap();
        let mut row = report(Some(oid));
        row.base_mode = Some(mode);
        row.approvals = ApprovalsReport { by: Some(by), checked: true };
        let finding = row.findings[0].clone();
        row.findings.push(Finding {
            kind: Kind::Security,
            severity: Severity::Warning,
            owner: Some("core".into()),
            line: None,
            col: None,
            library: Some("standard".into()),
            sample: Some("example".into()),
            ..finding.clone()
        });
        row.silenced.push(Silenced {
            finding: Finding { severity: Severity::Watch, ..finding },
            exception: Exception {
                rule: "no-print".into(),
                path: RelPath::new("a.py"),
                what: what.map(str::to_owned),
                expires,
                reason: "demo".into(),
                approved: "ana".into(),
            },
        });
        row.silenced_by_rule.push(RuleCount { rule: "no-print".into(), count: 1 });
        row.not_available.push(NotAvailable { rule: "lint".into(), engine: Clippy, why: "missing".into() });
        row.failed.push(Failed { rule: "lint".into(), engine: Git, code, stderr_tail: "failed".into() });
        row.skipped.push(Skipped {
            rule: "lint".into(),
            engine: Ruff,
            path: RelPath::new("b.py"),
            why: "ignored".into(),
        });
        row.covers_nothing.push(CoversNothing { rule: "lint".into(), engine: Pylint });
        row.not_applicable.push(NotApplicable { rule: "lint".into(), engine: Ruff, why: "no parameter".into() });
        row.expired.push(Expired {
            rule: "lint".into(),
            path: RelPath::new("a.py"),
            what: what.map(str::to_owned),
            expires: "2025-01-01".into(),
            reason: "demo".into(),
            approved: "ana".into(),
        });
        row.unverified.push(report::Unverified {
            rule: "lint".into(),
            path: RelPath::new("a.py"),
            what: what.map(str::to_owned),
            expires: "2027-01-01".into(),
            reason: "demo".into(),
            approved: "ana".into(),
            why: "unsigned".into(),
        });
        row.settings_silenced.push(SettingsSilencer {
            source,
            file: "ruff.toml".into(),
            setting: "ignore".into(),
            entry: "T201".into(),
            rule: "no-print".into(),
            silenced: 1,
        });
        for engine in [
            Clippy, SwiftLint, Ruff, AstGrep, Tessera, GolangciLint, Pylint, ClangTidy, ShellCheck, Git, Vulture,
            Periphery, Gitleaks, CargoAudit, Eslint, Mypy, Pmd, Detekt, Rubocop, Phpstan, Dart, Markdownlint, Yamllint,
            Actionlint, Hadolint, Vale, Stylelint, Sqlfluff, CargoMetadata, SwiftPackage, Ripgrep,
        ] {
            row.engines.push(EngineVersion::new(engine, version.map(str::to_owned)).with_tested(version.is_none()));
        }
        for (state, why) in [
            (RuleState::Ran, None),
            (RuleState::NotAvailable, Some("missing")),
            (RuleState::Failed, None),
            (RuleState::NotApplicable, Some("no parameter")),
            (RuleState::CoversNothing, Some("no files")),
        ] {
            row.record.push(RuleRecord {
                rule: "lint".into(),
                engine: Ruff,
                severity: "error".into(),
                state,
                why: why.map(str::to_owned),
                findings: if state == RuleState::Ran {
                    [None, Some(7)]
                        .map(|line| RecordFinding { path: RelPath::new("a.py"), line, what: "print".into() })
                        .into()
                } else {
                    vec![]
                },
                silenced: 0,
            });
        }
        assert!(serde_json::to_value(&row).is_ok(), "{mode:?} {by:?} {source:?}");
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
