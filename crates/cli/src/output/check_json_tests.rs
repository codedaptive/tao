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
        "base_mode", "expired", "unverified", "approvals", "settings_silenced", "skipped", "uncertain", "overrides_in_force",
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
        for engine in crate::all_engines::ALL_ENGINES {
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

#[test]
fn outside_strings_escape_control_characters() {
    for (control, raw, escaped) in [("esc", "\u{1b}", r"\u001b"), ("nul", "\0", r"\u0000"), ("cr", "\r", r"\r")] {
        for (field, pointer) in [
            ("finding rule", "/findings/0/rule"), ("finding path", "/findings/0/path"),
            ("finding what", "/findings/0/what"), ("finding fix", "/findings/0/fix"),
            ("finding owner", "/findings/0/owner"), ("finding library", "/findings/0/library"),
            ("finding sample", "/findings/0/sample"),
            ("silenced finding rule", "/silenced/0/finding/rule"), ("silenced finding path", "/silenced/0/finding/path"),
            ("silenced finding what", "/silenced/0/finding/what"), ("silenced finding fix", "/silenced/0/finding/fix"),
            ("silenced finding owner", "/silenced/0/finding/owner"), ("silenced finding library", "/silenced/0/finding/library"),
            ("silenced finding sample", "/silenced/0/finding/sample"), ("failed rule", "/failed/0/rule"),
            ("failed stderr_tail", "/failed/0/stderr_tail"), ("exception rule", "/silenced/0/exception/rule"),
            ("exception path", "/silenced/0/exception/path"), ("exception what", "/silenced/0/exception/what"),
            ("exception reason", "/silenced/0/exception/reason"), ("exception approved", "/silenced/0/exception/approved"),
            ("not_available rule", "/not_available/0/rule"), ("not_available why", "/not_available/0/why"),
            ("skipped rule", "/skipped/0/rule"), ("skipped path", "/skipped/0/path"), ("skipped why", "/skipped/0/why"),
            ("covers_nothing rule", "/covers_nothing/0/rule"), ("not_applicable rule", "/not_applicable/0/rule"),
            ("not_applicable why", "/not_applicable/0/why"),
            ("expired rule", "/expired/0/rule"), ("expired path", "/expired/0/path"),
            ("expired what", "/expired/0/what"), ("expired reason", "/expired/0/reason"),
            ("expired approved", "/expired/0/approved"), ("unverified rule", "/unverified/0/rule"),
            ("unverified path", "/unverified/0/path"), ("unverified what", "/unverified/0/what"),
            ("unverified reason", "/unverified/0/reason"), ("unverified approved", "/unverified/0/approved"),
            ("unverified why", "/unverified/0/why"), ("silenced_by_rule rule", "/silenced_by_rule/0/rule"),
            ("settings_silenced file", "/settings_silenced/0/file"), ("settings_silenced setting", "/settings_silenced/0/setting"),
            ("settings_silenced entry", "/settings_silenced/0/entry"), ("settings_silenced rule", "/settings_silenced/0/rule"),
            ("engines version", "/engines/0/version"), ("next", "/next"),
        ] {
            let case = format!("{control} in {field}");
            let input = format!("before{raw}after");
            let mut row = report(None);
            row.failed.push(report::Failed { rule: "rule".into(), engine: Engine::Ruff, code: None, stderr_tail: "error".into() });
            row.silenced.push(report::Silenced {
                finding: row.findings[0].clone(),
                exception: rules::Exception::new("rule", "path", "reason", "approved"),
            });
            row.not_available.push(report::NotAvailable { rule: "rule".into(), engine: Engine::Ruff, why: "why".into() });
            row.skipped.push(report::Skipped { rule: "rule".into(), engine: Engine::Ruff, path: RelPath::new("path"), why: "why".into() });
            row.covers_nothing.push(report::CoversNothing { rule: "rule".into(), engine: Engine::Ruff });
            row.not_applicable.push(report::NotApplicable { rule: "rule".into(), engine: Engine::Ruff, why: "why".into() });
            row.expired.push(report::Expired {
                rule: "rule".into(), path: RelPath::new("path"), what: None, expires: "2025-01-01".into(),
                reason: "reason".into(), approved: "approved".into(),
            });
            row.unverified.push(report::Unverified {
                rule: "rule".into(), path: RelPath::new("path"), what: None, expires: "2025-01-01".into(),
                reason: "reason".into(), approved: "approved".into(), why: "why".into(),
            });
            row.silenced_by_rule.push(report::RuleCount { rule: "rule".into(), count: 1 });
            row.settings_silenced.push(report::SettingsSilencer {
                source: report::SettingsSource::Project, file: "file".into(), setting: "setting".into(),
                entry: "entry".into(), rule: "rule".into(), silenced: 1,
            });
            row.engines.push(report::EngineVersion::new(Engine::Ruff, Some("version".into())));
            let finding = &mut row.findings[0];
            let silenced = &mut row.silenced[0];
            let exception = &mut silenced.exception;
            match field {
                "finding rule" => finding.rule = input.clone(),
                "finding path" => finding.path = RelPath::new(&input),
                "finding what" => finding.what = input.clone(),
                "finding fix" => finding.fix = input.clone(),
                "finding owner" => finding.owner = Some(input.clone()),
                "finding library" => finding.library = Some(input.clone()),
                "finding sample" => finding.sample = Some(input.clone()),
                "silenced finding rule" => silenced.finding.rule = input.clone(),
                "silenced finding path" => silenced.finding.path = RelPath::new(&input),
                "silenced finding what" => silenced.finding.what = input.clone(),
                "silenced finding fix" => silenced.finding.fix = input.clone(),
                "silenced finding owner" => silenced.finding.owner = Some(input.clone()),
                "silenced finding library" => silenced.finding.library = Some(input.clone()),
                "silenced finding sample" => silenced.finding.sample = Some(input.clone()),
                "failed rule" => row.failed[0].rule = input.clone(),
                "failed stderr_tail" => row.failed[0].stderr_tail = input.clone(),
                "exception rule" => exception.rule = input.clone(),
                "exception path" => exception.path = RelPath::new(&input),
                "exception what" => exception.what = Some(input.clone()),
                "exception reason" => exception.reason = input.clone(),
                "exception approved" => exception.approved = input.clone(),
                "not_available rule" => row.not_available[0].rule = input.clone(),
                "not_available why" => row.not_available[0].why = input.clone(),
                "skipped rule" => row.skipped[0].rule = input.clone(),
                "skipped path" => row.skipped[0].path = RelPath::new(&input),
                "skipped why" => row.skipped[0].why = input.clone(),
                "covers_nothing rule" => row.covers_nothing[0].rule = input.clone(),
                "not_applicable rule" => row.not_applicable[0].rule = input.clone(),
                "not_applicable why" => row.not_applicable[0].why = input.clone(),
                "expired rule" => row.expired[0].rule = input.clone(),
                "expired path" => row.expired[0].path = RelPath::new(&input),
                "expired what" => row.expired[0].what = Some(input.clone()),
                "expired reason" => row.expired[0].reason = input.clone(),
                "expired approved" => row.expired[0].approved = input.clone(),
                "unverified rule" => row.unverified[0].rule = input.clone(),
                "unverified path" => row.unverified[0].path = RelPath::new(&input),
                "unverified what" => row.unverified[0].what = Some(input.clone()),
                "unverified reason" => row.unverified[0].reason = input.clone(),
                "unverified approved" => row.unverified[0].approved = input.clone(),
                "unverified why" => row.unverified[0].why = input.clone(),
                "silenced_by_rule rule" => row.silenced_by_rule[0].rule = input.clone(),
                "settings_silenced file" => row.settings_silenced[0].file = input.clone(),
                "settings_silenced setting" => row.settings_silenced[0].setting = input.clone(),
                "settings_silenced entry" => row.settings_silenced[0].entry = input.clone(),
                "settings_silenced rule" => row.settings_silenced[0].rule = input.clone(),
                "engines version" => row.engines[0].version = Some(input.clone()),
                _ => {}
            }
            let next = if field == "next" { input.as_str() } else { "next" };
            let text = check_json(&row, 1, next).to_string();
            assert!(text.contains(escaped), "{case}: missing escape");
            assert!(!text.contains(raw), "{case}: raw control character");
            let parsed: serde_json::Value = serde_json::from_str(&text).unwrap();
            assert_eq!(parsed.pointer(pointer).and_then(|v| v.as_str()), Some(input.as_str()), "{case}: round trip");
        }
    }
}
