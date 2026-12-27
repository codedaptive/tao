// codechi:test zit
//! Counted rule runs across adapters, including clippy without a Cargo project, with a fake host and temporary folders.

use crate::host::Host;
use crate::run_rules_counted_with::run_rules_counted_with;
use crate::{NotAvailableCause, RuleRun};
use ports::Files;
use procio::{Cmd, Output, ProcError};
use rules::{Engine, Finding, Kind, RelPath, RuleFile, RuleOutcome, Severity};
use std::cell::Cell;
use std::fs;
use std::path::Path;

/// `bad-output` and `empty-output` each name a config of their own, which the fake host never reads: it keeps the
/// ruff rules from sharing a run, so each prints its own output. `refused` shares with `found` but stops before
/// running, so `found`'s run selects E711 alone.
const RULES: &str = r#"version = 1
owner = "repo"
[[rule]]
id = "found"
engine = "ruff"
check = "E711"
severity = "warning"
fix = "f"
[[rule]]
id = "bad-output"
engine = "ruff"
check = "F401"
config = "/no/such/engines-zit-bad-output.toml"
fix = "f"
[[rule]]
id = "empty-output"
engine = "ruff"
check = "E501"
config = "/no/such/engines-zit-empty-output.toml"
fix = "f"
[[rule]]
id = "refused"
engine = "ruff"
check = "flake8-bugbear"
fix = "f"
[[rule]]
id = "slop"
engine = "ting"
check = "slop"
fix = "f"
[[rule]]
id = "absent"
engine = "swiftlint"
check = "force_cast"
fix = "f"
"#;

const FINDINGS: &str = r#"[{"code":"E711","filename":"a.py","location":{"row":1,"column":2},"message":"é"}]"#;

#[test]
fn counted_runs_keep_order_outcomes_and_distinguish_empty_from_not_run() {
    let root = std::env::temp_dir().join(format!("engines-zit-{}-counted-rules", std::process::id()));
    fs::create_dir(&root).unwrap();
    let repo = fs::canonicalize(root).unwrap();
    let file = RuleFile::parse(RULES, Path::new(".")).unwrap();
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        if cmd.args.iter().any(|arg| arg == "--select=E711") {
            Ok(Output { code: Some(1), stdout: FINDINGS.as_bytes().to_vec(), stderr: vec![] })
        } else if cmd.args.iter().any(|arg| arg == "--select=F401") {
            Ok(Output { code: Some(2), stdout: b"bad\xff".to_vec(), stderr: b"oops".to_vec() })
        } else if cmd.args.iter().any(|arg| arg == "--select=E501") {
            Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] })
        } else {
            panic!("unexpected check command: {cmd:?}")
        }
    };
    let raw_chars = Cell::new(None);
    let host = Host {
        ports: crate::disk_ports::disk_ports(),
        run: &run, on_path: &|program| program == "ruff", raw_chars: &raw_chars,
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = run_rules_counted_with(&file, &repo, &[], &host, &[]);
    fs::remove_dir_all(&repo).unwrap();

    let quality_warning = (Engine::Ruff, Kind::Quality, Severity::Warning);
    let mut found = Finding::new("found", quality_warning, RelPath::new("a.py"), 1, Some(2), "é", "f");
    found.owner = Some("repo".into());
    assert_eq!(got, vec![
        RuleRun::new(
            "found".into(),
            Engine::Ruff,
            RuleOutcome::Findings(vec![found]),
            Some(81),
        ),
        RuleRun::new(
            "bad-output".into(),
            Engine::Ruff,
            RuleOutcome::Failed { rule: "bad-output".into(), engine: Engine::Ruff, code: Some(2), stderr: "oops".into(), errors: Vec::new() },
            Some(8),
        ),
        RuleRun::new(
            "empty-output".into(),
            Engine::Ruff,
            RuleOutcome::Failed { rule: "empty-output".into(), engine: Engine::Ruff, code: Some(0), stderr: "ruff printed no JSON findings: ".into(), errors: Vec::new() },
            Some(0),
        ),
        RuleRun::new(
            "refused".into(),
            Engine::Ruff,
            RuleOutcome::Failed { rule: "refused".into(), engine: Engine::Ruff, code: None, stderr: "ruff check `flake8-bugbear`: `flake8-bugbear` is not a rule code, a code prefix or ALL, so cctao cannot tell which findings it selects".into(), errors: Vec::new() },
            None,
        )
        .with_files(vec![]).with_reads(vec![]),
        RuleRun::new(
            "slop".into(),
            Engine::Tessera,
            RuleOutcome::NotAvailable { rule: "slop".into(), engine: Engine::Tessera, why: format!("no adapter for {} in this build", Engine::Tessera.name()) },
            None,
        )
        .with_cause(NotAvailableCause::Other)
        .with_files(vec![]).with_reads(vec![]),
        RuleRun::new(
            "absent".into(),
            Engine::SwiftLint,
            RuleOutcome::NotAvailable { rule: "absent".into(), engine: Engine::SwiftLint, why: "swiftlint not found on PATH".into() },
            None,
        )
        .with_cause(NotAvailableCause::EngineNotOnPath)
        .with_files(vec![]).with_reads(vec![]),
    ]);
    assert_eq!(got.iter().filter_map(|run| run.raw_chars).sum::<usize>(), 89);
    assert_eq!(got.iter().filter(|run| run.raw_chars.is_some()).count(), 3);
}

#[test]
fn counted_runs_report_unreadable_read_list_configs() {
    let folder = Path::new(crate::fake_top::FAKE_TOP);
    let file = RuleFile::parse(r#"version = 1
[[rule]]
id = "casts"
engine = "swiftlint"
check = "force_cast"
config = "config.yml"
fix = "f"
"#, Path::new(".")).unwrap();
    let finding = Finding::new(
        "casts", (Engine::SwiftLint, Kind::Quality, Severity::Error), RelPath::new("A.swift"),
        1, Some(2), "forced cast", "f",
    );
    let base = ports_fakes::FakeFiles::new().with_file(folder.join("A.swift"), b"let x = 1").resolve_dir(folder).unwrap();
    let rows: [(&str, Option<&[u8]>, RuleOutcome, Option<Vec<RelPath>>); 3] = [
        ("not UTF-8", Some(b"\xff\xfe"), RuleOutcome::Failed {
            rule: "casts".into(), engine: Engine::SwiftLint, code: None,
            stderr: format!("{}: cctao cannot read it: not UTF-8 text; exceptions go in the rule file", base.join("config.yml").display()),
            errors: vec![],
        }, None),
        ("readable", Some(b"rules: {}"), RuleOutcome::Findings(vec![finding.clone()]), Some(vec![RelPath::new("config.yml")])),
        ("absent", None, RuleOutcome::Findings(vec![finding]), Some(vec![])),
    ];
    let mut actual = Vec::new();
    let mut expected = Vec::new();
    for (name, config, outcome, reads) in rows {
        let repo = crate::fake_copy::fake_copy(&["A.swift"]);
        let files = ports_fakes::FakeFiles::new().with_file(folder.join("A.swift"), b"let x = 1");
        let files = match config {
            Some(bytes) => files.with_file(folder.join("config.yml"), bytes),
            None => files,
        };
        let calls = Cell::new(0);
        let run = |_: &Cmd| -> Result<Output, ProcError> {
            calls.set(calls.get() + 1);
            Ok(Output {
                code: Some(2),
                stdout: br#"[{"file":"A.swift","line":1,"character":2,"reason":"forced cast","rule_id":"force_cast"}]"#.to_vec(),
                stderr: vec![],
            })
        };
        let host = Host {
            ports: crate::EnginePorts { repo: &repo, files: &files, ..crate::fake_ports::fake_ports() },
            run: &run, on_path: &|program| program == "swiftlint", raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let got = run_rules_counted_with(&file, folder, &[], &host, &[]);
        actual.push((name, calls.get(), got.into_iter().map(|run| (run.outcome, run.reads)).collect::<Vec<_>>()));
        expected.push((name, 1, vec![(outcome, reads)]));
    }
    assert_eq!(actual, expected);
}

#[test]
fn counted_clippy_without_cargo_project_is_not_available_without_running() {
    let root = std::env::temp_dir().join(format!("engines-zit-{}-no-cargo-project", std::process::id()));
    fs::create_dir(&root).unwrap();
    let repo = fs::canonicalize(root).unwrap();
    assert!(repo.ancestors().all(|dir| !dir.join("Cargo.toml").is_file()));
    let file = RuleFile::parse(r#"version = 1
owner = "repo"
[[rule]]
id = "no-cargo"
engine = "clippy"
check = "clippy::bool_comparison"
fix = "f"
"#, Path::new(".")).unwrap();
    let raw_chars = Cell::new(None);
    let host = Host {
        ports: crate::disk_ports::disk_ports(),
        run: &|cmd| panic!("unexpected command: {cmd:?}"),
        on_path: &|program| matches!(program, "cargo-clippy" | "clippy-driver" | "cargo"),
        raw_chars: &raw_chars,
        skipped: &Default::default(),
        uncertain: &Default::default(),
        base: None,
        only: &[],
        settings: &[],
    };
    let got = run_rules_counted_with(&file, &repo, &[], &host, &[]);
    fs::remove_dir_all(&repo).unwrap();
    assert_eq!(got, vec![RuleRun::new(
        "no-cargo".into(),
        Engine::Clippy,
        RuleOutcome::NotAvailable {
            rule: "no-cargo".into(),
            engine: Engine::Clippy,
            why: "no Cargo.toml at or above the rule file's folder".into(),
        },
        None,
    ).with_cause(NotAvailableCause::NoCargoProject).with_files(vec![]).with_reads(vec![])]);
}
