// codechi:test rit
use crate::test_json::to_json;
use crate::{BaseMode, Counts, CoversNothing, EngineVersion, Expired, NotApplicable, Report, RuleCount};
use crate::Oid;
use rules::{Engine, RelPath};

const COUNTS: &str = concat!(
    r#"{"findings":0,"errors":0,"warnings":0,"quality":0,"security":0,"silenced":0,"not_available":0,"failed":0,"#,
    r#""skipped":0,"not_applicable":0,"covers_nothing":0,"expired":0,"unverified":0}"#,
);
#[test]
fn skipped_serializes_in_given_order_with_its_count() {
    let report = empty(None).with_skipped(vec![
        crate::Skipped { rule: "z".into(), engine: Engine::Ruff, path: RelPath::new("z.py"), why: "missing".into() },
        crate::Skipped { rule: "a".into(), engine: Engine::Clippy, path: RelPath::new("a.rs"), why: "unreadable".into() },
    ]);
    assert_eq!(to_json(&report), concat!(
        r#"{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":["#,
        r#"{"rule":"z","engine":"ruff","path":"z.py","why":"missing"},"#,
        r#"{"rule":"a","engine":"clippy","path":"a.rs","why":"unreadable"}],"base_mode":null,"#,
        r#""covers_nothing":[],"not_applicable":[],"expired":[],"unverified":[],"approvals":{"by":null,"#,
        r#""checked":false},"date":"","silenced_by_rule":[],"engines":[],"settings_silenced":[],"counts":{"#,
        r#""findings":0,"errors":0,"warnings":0,"quality":0,"security":0,"silenced":0,"not_available":0,"#,
        r#""failed":0,"skipped":2,"not_applicable":0,"covers_nothing":0,"expired":0,"unverified":0}}"#,
    ));
}

const HEX: &str = "0123456789abcdef0123456789abcdef01234567";

fn empty(base: Option<Oid>) -> Report {
    Report {
        findings: Vec::new(),
        silenced: Vec::new(),
        exceptions_in_force: 0,
        not_available: Vec::new(),
        failed: Vec::new(),
        skipped: Vec::new(),
        base,
        base_mode: None,
        covers_nothing: Vec::new(),
        not_applicable: Vec::new(),
        expired: Vec::new(),
        unverified: Vec::new(),
        approvals: crate::ApprovalsReport::default(),
        date: String::new(),
        silenced_by_rule: Vec::new(),
        engines: Vec::new(),
        settings_silenced: Vec::new(),
        record: Vec::new(),
        counts: Counts {
            findings: 0,
            errors: 0,
            warnings: 0,
            quality: 0,
            security: 0,
            silenced: 0,
            not_available: 0,
            failed: 0,
            skipped: 0,
            not_applicable: 0,
            covers_nothing: 0,
            expired: 0,
            unverified: 0,
        },
    }
}

#[test]
fn a_nonempty_record_does_not_change_report_json() {
    let report = Report {
        record: vec![crate::RuleRecord {
            rule: "q".into(), engine: Engine::Clippy, severity: "error".into(),
            state: crate::RuleState::Ran, why: None, findings: vec![], silenced: 0,
        }],
        ..empty(None)
    };
    assert_eq!(to_json(&report), to_json(&empty(None)));
}

#[test]
fn no_base_leaves_base_out_and_keeps_exceptions_in_force_at_zero() {
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base_mode":null,"#,
            r#""covers_nothing":[],"not_applicable":[],"expired":[],"unverified":[],"approvals":{{"by":null,"#,
            r#""checked":false}},"date":"","silenced_by_rule":[],"engines":[],"settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
    );
    assert_eq!(to_json(&empty(None)), expected);
}

#[test]
fn a_base_serializes_as_its_hex_text() {
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base":"{HEX}","#,
            r#""base_mode":"compare","covers_nothing":[],"not_applicable":[],"expired":[],"unverified":[],"#,
            r#""approvals":{{"by":null,"checked":false}},"date":"","silenced_by_rule":[],"engines":[],"#,
            r#""settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
        HEX = HEX,
    );
    let report = Report { base_mode: Some(BaseMode::Compare), ..empty(Oid::parse(HEX)) };
    assert_eq!(to_json(&report), expected);
}

#[test]
fn exceptions_in_force_carries_its_count() {
    let report = Report { exceptions_in_force: 3, ..empty(None) };
    assert!(to_json(&report).contains(r#""exceptions_in_force":3,"#));
}

#[test]
fn the_date_and_silenced_by_rule_serialize_in_their_order_before_counts() {
    let report = Report {
        date: "2026-11-20".to_string(),
        silenced_by_rule: vec![
            RuleCount { rule: "b".to_string(), count: 2 },
            RuleCount { rule: "a".to_string(), count: 1 },
        ],
        ..empty(None)
    };
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base_mode":null,"#,
            r#""covers_nothing":[],"not_applicable":[],"expired":[],"unverified":[],"approvals":{{"by":null,"#,
            r#""checked":false}},"date":"2026-11-20","silenced_by_rule":[{{"rule":"b","count":2}},{{"rule":"a","#,
            r#""count":1}}],"engines":[],"settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
    );
    assert_eq!(to_json(&report), expected);
}

#[test]
fn default_is_the_empty_report_with_no_base() {
    assert_eq!(Report::default(), empty(None));
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base_mode":null,"#,
            r#""covers_nothing":[],"not_applicable":[],"expired":[],"unverified":[],"approvals":{{"by":null,"#,
            r#""checked":false}},"date":"","silenced_by_rule":[],"engines":[],"settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
    );
    assert_eq!(to_json(&Report::default()), expected);
}

#[test]
fn the_default_has_no_engines_and_serializes_them_as_an_empty_list() {
    let report = Report::default();
    assert!(report.engines.is_empty());
    assert!(to_json(&report).contains(r#","silenced_by_rule":[],"engines":[],"settings_silenced":[],"counts":"#));
}

#[test]
fn engines_serialize_in_the_order_given_with_a_missing_version_as_null() {
    let report = Report {
        engines: vec![
            EngineVersion::new(Engine::Ruff, Some("0.6.0".to_string())),
            EngineVersion::new(Engine::Clippy, None).with_tested(false),
        ],
        ..empty(None)
    };
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base_mode":null,"#,
            r#""covers_nothing":[],"not_applicable":[],"expired":[],"unverified":[],"approvals":{{"by":null,"#,
            r#""checked":false}},"date":"","silenced_by_rule":[],"engines":[{{"engine":"ruff","#,
            r#""version":"0.6.0","tested":true}},{{"engine":"clippy","version":null,"tested":false}}],"#,
            r#""settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
    );
    assert_eq!(to_json(&report), expected);
}

#[test]
fn settings_silenced_serializes_between_engines_and_counts() {
    let report = Report {
        settings_silenced: vec![crate::SettingsSilencer {
            source: crate::SettingsSource::Project, file: "pyproject.toml".into(),
            setting: "lint.ignore".into(), entry: "S101".into(), rule: "security".into(), silenced: 3,
        }],
        ..empty(None)
    };
    let expected = format!(concat!(
        r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base_mode":null,"#,
        r#""covers_nothing":[],"not_applicable":[],"expired":[],"unverified":[],"approvals":{{"by":null,"#,
        r#""checked":false}},"date":"","silenced_by_rule":[],"engines":[],"settings_silenced":[{{"source":"project","#,
        r#""file":"pyproject.toml","setting":"lint.ignore","entry":"S101","rule":"security","silenced":3}}],"counts":{COUNTS}}}"#,
    ), COUNTS = COUNTS);
    assert_eq!(to_json(&report), expected);
}

#[test]
fn not_applicable_serializes_after_base_and_before_the_date() {
    let report = Report {
        not_applicable: vec![NotApplicable {
            rule: "swift-x".to_string(),
            engine: Engine::SwiftLint,
            why: "no reason given".to_string(),
        }],
        date: "2026-11-20".to_string(),
        ..empty(Oid::parse(HEX))
    };
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base":"{HEX}","#,
            r#""base_mode":null,"covers_nothing":[],"not_applicable":[{{"rule":"swift-x","engine":"swiftlint","#,
            r#""why":"no reason given"}}],"expired":[],"unverified":[],"approvals":{{"by":null,"checked":false}},"#,
            r#""date":"2026-11-20","silenced_by_rule":[],"engines":[],"settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
        HEX = HEX,
    );
    assert_eq!(to_json(&report), expected);
}

#[test]
fn covers_nothing_serializes_after_base_and_before_not_applicable() {
    let report = Report {
        covers_nothing: vec![CoversNothing { rule: "own-x".to_string(), engine: Engine::SwiftLint }],
        not_applicable: vec![NotApplicable {
            rule: "tm-y".to_string(),
            engine: Engine::Ruff,
            why: "no file its engine checks".to_string(),
        }],
        ..empty(Oid::parse(HEX))
    };
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base":"{HEX}","#,
            r#""base_mode":null,"covers_nothing":[{{"rule":"own-x","engine":"swiftlint"}}],"#,
            r#""not_applicable":[{{"rule":"tm-y","engine":"ruff","why":"no file its engine checks"}}],"expired":[],"#,
            r#""unverified":[],"approvals":{{"by":null,"checked":false}},"date":"","silenced_by_rule":[],"#,
            r#""engines":[],"settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
        HEX = HEX,
    );
    assert_eq!(to_json(&report), expected);
}

#[test]
fn expired_serializes_after_not_applicable_and_before_the_date() {
    let report = Report {
        not_applicable: vec![NotApplicable {
            rule: "swift-x".to_string(),
            engine: Engine::SwiftLint,
            why: "no reason given".to_string(),
        }],
        expired: vec![Expired {
            rule: "no-unwrap".to_string(),
            path: RelPath::new("src/a.rs"),
            what: None,
            expires: "2026-11-19".to_string(),
            reason: "startup only".to_string(),
            approved: "maintainer, 2026-11-17".to_string(),
        }],
        date: "2026-11-20".to_string(),
        ..empty(None)
    };
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base_mode":null,"#,
            r#""covers_nothing":[],"not_applicable":[{{"rule":"swift-x","engine":"swiftlint","#,
            r#""why":"no reason given"}}],"expired":[{{"rule":"no-unwrap","path":"src/a.rs","what":null,"#,
            r#""expires":"2026-11-19","reason":"startup only","approved":"maintainer, 2026-11-17"}}],"unverified":[],"#,
            r#""approvals":{{"by":null,"checked":false}},"date":"2026-11-20","silenced_by_rule":[],"engines":[],"#,
            r#""settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
    );
    assert_eq!(to_json(&report), expected);
}

#[test]
fn unverified_and_approvals_serialize_after_expired() {
    let report = Report {
        unverified: vec![crate::Unverified {
            rule: "r".into(), path: RelPath::new("a.rs"), what: None,
            expires: "2026-12-31".into(), reason: "reason".into(),
            approved: "maintainer".into(), why: "not signed".into(),
        }],
        approvals: crate::ApprovalsReport { by: Some(rules::ApprovalsBy::Signature), checked: true },
        ..empty(None)
    };
    let expected = format!(
        concat!(
            r#"{{"findings":[],"silenced":[],"exceptions_in_force":0,"not_available":[],"failed":[],"skipped":[],"base_mode":null,"#,
            r#""covers_nothing":[],"not_applicable":[],"expired":[],"unverified":[{{"rule":"r","path":"a.rs","#,
            r#""what":null,"expires":"2026-12-31","reason":"reason","approved":"maintainer","why":"not signed"}}],"#,
            r#""approvals":{{"by":"signature","checked":true}},"date":"","silenced_by_rule":[],"engines":[],"#,
            r#""settings_silenced":[],"counts":{COUNTS}}}"#,
        ),
        COUNTS = COUNTS,
    );
    assert_eq!(to_json(&report), expected);
}
