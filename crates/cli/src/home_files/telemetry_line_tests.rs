// codechi:test zut
//! ZUT for telemetry_line: the whole line from given run fields and a given report, keys in the contract's order;
//! `base_mode` is the report's, null without a base. The text outside the `engines` array is compared exactly; each
//! entry of the array by its `engine`, `version`, and `tested` fields.

use super::{TelemetryRun, telemetry_line};
use report::{BaseMode, EngineVersion, RecordFinding, Report, RuleRecord, RuleState};
use rules::{Engine, Kind, RelPath};
use serde_json::Value;
use std::path::Path;

type EngineFields = Vec<(Option<Value>, Option<Value>, Option<Value>)>;

/// The line up to and including `"engines":[`, each entry's `engine`, `version`, and `tested`, and the line from the
/// array's closing `]` on.
fn split_engines(line: &str) -> (&str, EngineFields, &str) {
    let open = line.find(r#""engines":["#).unwrap() + r#""engines":"#.len();
    let mut stream = serde_json::Deserializer::from_str(&line[open..]).into_iter::<Value>();
    let engines = stream.next().unwrap().unwrap();
    let close = open + stream.byte_offset() - 1;
    let fields = engines
        .as_array()
        .unwrap()
        .iter()
        .map(|entry| (entry.get("engine").cloned(), entry.get("version").cloned(), entry.get("tested").cloned()))
        .collect();
    (&line[..=open], fields, &line[close..])
}

#[test]
fn every_base_mode_serializes_to_text() {
    for mode in [None, Some(BaseMode::Compare), Some(BaseMode::AddedLines)] {
        assert!(serde_json::to_string(&mode).is_ok(), "base_mode {mode:?}");
    }
}

#[test]
fn every_kind_serializes_to_text() {
    for kind in [None, Some(Kind::Quality), Some(Kind::Security)] {
        assert!(serde_json::to_string(&kind).is_ok(), "kind {kind:?}");
    }
}

#[test]
fn path_slices_serialize_to_text() {
    let paths = [RelPath::new("src/a.py"), RelPath::new("src/β\".py")];
    for (name, row) in [("empty", &paths[..0]), ("multiple paths", &paths[..])] {
        assert!(serde_json::to_string(row).is_ok(), "{name}");
    }
}

const ENGINES: [Engine; 31] = {
    use Engine::*;
    [
        Clippy, SwiftLint, Ruff, AstGrep, Tessera, GolangciLint, Pylint, ClangTidy, ShellCheck, Git, Vulture,
        Periphery, Gitleaks, CargoAudit, Eslint, Mypy, Pmd, Detekt, Rubocop, Phpstan, Dart, Markdownlint, Yamllint,
        Actionlint, Hadolint, Vale, Stylelint, Sqlfluff, CargoMetadata, SwiftPackage, Ripgrep,
    ]
};

#[test]
fn every_engine_version_serializes_to_text() {
    let empty = Vec::<EngineVersion>::new();
    assert!(serde_json::to_string(&empty).is_ok(), "empty engines");
    for engine in ENGINES {
        for (name, engines) in [
            ("unknown", vec![EngineVersion::new(engine, None)]),
            ("untested", vec![EngineVersion::new(engine, Some("1.0".into())).with_tested(false)]),
        ] {
            assert!(serde_json::to_string(&engines).is_ok(), "{engine:?} {name}");
        }
    }
}

#[test]
fn every_rule_record_serializes_to_text() {
    use RuleState::*;

    let empty = Vec::<RuleRecord>::new();
    assert!(serde_json::to_string(&empty).is_ok(), "empty record");
    for engine in ENGINES {
        for (state, why) in [
            (Ran, None),
            (NotAvailable, Some("missing engine")),
            (Failed, None),
            (NotApplicable, Some("missing parameter")),
            (CoversNothing, Some("no files")),
        ] {
            let record = vec![RuleRecord {
                rule: "no-eval".into(),
                engine,
                severity: "error".into(),
                state,
                why: why.map(str::to_owned),
                findings: if state == Ran {
                    [None, Some(3)]
                        .map(|line| RecordFinding { path: RelPath::new("a.py"), line, what: "eval".into() })
                        .into()
                } else {
                    vec![]
                },
                silenced: 0,
            }];
            assert!(serde_json::to_string(&record).is_ok(), "{engine:?} {state:?}");
        }
    }
}

#[test]
fn telemetry_line_writes_the_run_and_the_report_in_order() {
    let two_paths = [RelPath::new("src/a.py"), RelPath::new("src/b.py")];
    let one_rule = Report {
        engines: vec![EngineVersion::new(Engine::Ruff, Some("0.6.0".to_owned()))],
        record: vec![RuleRecord {
            rule: "no-eval".to_owned(),
            engine: Engine::Ruff,
            severity: "error".to_owned(),
            state: RuleState::Ran,
            why: None,
            findings: vec![RecordFinding { path: RelPath::new("src/a.py"), line: Some(3), what: "eval used".to_owned() }],
            silenced: 0,
        }],
        base_mode: Some(BaseMode::Compare),
        ..Report::default()
    };
    let whole_tree = TelemetryRun { folder: Path::new("/work/repo"), base: None, kind: None, paths: &[], exit: 0 };
    let rows: [(&str, TelemetryRun, &Report, &str); 3] = [
        (
            "whole tree, no base or kind, empty report",
            whole_tree,
            &Report::default(),
            r#"{"format":1,"time":"1970-01-01T00:00:00Z","version":"0.5.0","folder":"/work/repo","head":"def456","base":null,"base_mode":null,"kind":null,"paths":[],"exit":0,"engines":[],"rules":[]}"#,
        ),
        (
            "base compared, kind security, two paths, one engine and one rule",
            TelemetryRun {
                folder: Path::new("/work/repo"),
                base: Some("abc123"),
                kind: Some(Kind::Security),
                paths: &two_paths,
                exit: 1,
            },
            &one_rule,
            r#"{"format":1,"time":"1970-01-01T00:00:00Z","version":"0.5.0","folder":"/work/repo","head":"def456","base":"abc123","base_mode":"compare","kind":"security","paths":["src/a.py","src/b.py"],"exit":1,"engines":[{"engine":"ruff","version":"0.6.0","tested":true}],"rules":[{"rule":"no-eval","engine":"ruff","severity":"error","state":"ran","why":null,"findings":[{"path":"src/a.py","line":3,"what":"eval used"}],"silenced":0}]}"#,
        ),
        (
            "a quote in the folder is escaped",
            TelemetryRun { folder: Path::new("/work/a\"b"), base: None, kind: None, paths: &[], exit: 0 },
            &Report::default(),
            r#"{"format":1,"time":"1970-01-01T00:00:00Z","version":"0.5.0","folder":"/work/a\"b","head":"def456","base":null,"base_mode":null,"kind":null,"paths":[],"exit":0,"engines":[],"rules":[]}"#,
        ),
    ];
    for (case, run, report, expected) in rows {
        let line = telemetry_line(&run, 0, "0.5.0", "def456", report);
        assert_eq!(split_engines(&line), split_engines(expected), "{case}: {line}");
    }
}

#[cfg(unix)]
#[test]
fn telemetry_line_writes_invalid_folder_bytes_lossily() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;

    let folder = Path::new(OsStr::from_bytes(b"/work/\xff"));
    let run = TelemetryRun { folder, base: None, kind: None, paths: &[], exit: 0 };
    assert_eq!(
        telemetry_line(&run, 0, "0.5.0", "def456", &Report::default()),
        r#"{"format":1,"time":"1970-01-01T00:00:00Z","version":"0.5.0","folder":"/work/�","head":"def456","base":null,"base_mode":null,"kind":null,"paths":[],"exit":0,"engines":[],"rules":[]}"#
    );
}
