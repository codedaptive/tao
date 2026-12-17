// codechi:test zut
use crate::availability_with::availability_with;
use crate::engine_hits_with::engine_hits_with;
use crate::engine_version::engine_version;
use crate::engine_versions::engine_versions;
use crate::flow_ready::flow_ready;
use crate::host::Host;
use crate::ruff::{run_ruff_merged, RuffMerge};
use crate::types::{Availability, Stop};
use procio::{Cmd, Output, ProcError};
use rules::{Engine, RuleFile, SettingsWin};
use std::cell::{Cell, RefCell};
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-folder";

const MISSING: &str = "shellcheck 0.6.0 lacks -f json1, which cctao uses for this rule; install shellcheck 0.7.0 or later";

#[test]
fn availability_with_rows() {
    let cases = [
        ("tested", Engine::Ruff, true, Some(0), "ruff 0.17.4\n", Availability::Available, 1),
        ("newer", Engine::Ruff, true, Some(0), "ruff 0.18.0\n", Availability::Available, 1),
        ("older", Engine::Ruff, true, Some(0), "ruff 0.16.0\n", Availability::Available, 1),
        ("probe fails", Engine::Ruff, true, Some(2), "ruff 0.17.4\n", Availability::Available, 1),
        ("probe prints nothing", Engine::Ruff, true, Some(0), "", Availability::Available, 1),
        ("missing json1", Engine::ShellCheck, true, Some(0), "version: 0.6.0\n",
            Availability::NotAvailable { why: MISSING.into() }, 1),
        (
            "not on PATH",
            Engine::Ruff,
            false,
            Some(0),
            "ruff 0.17.4\n",
            Availability::NotAvailable { why: "ruff not found on PATH".into() },
            0,
        ),
        (
            "Tessera",
            Engine::Tessera,
            true,
            Some(0),
            "",
            Availability::NotAvailable { why: "no adapter for ting in this build".into() },
            0,
        ),
    ];
    let mut wrong = Vec::new();
    for (name, engine, found, code, stdout, expected, probes) in cases {
        let runs = Cell::new(0);
        let run = |_: &Cmd| -> Result<Output, ProcError> {
            runs.set(runs.get() + 1);
            Ok(Output { code, stdout: stdout.as_bytes().to_vec(), stderr: vec![] })
        };
        let host = Host { run: &run, on_path: &|_| found, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        let got = availability_with(engine, Path::new(FOLDER), &host, engine_version);
        if got != expected || runs.get() != probes {
            wrong.push(format!("{name}: got {got:?} after {} runs", runs.get()));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn availability_and_a_check_agree_on_missing_json1() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"shellcheck\"\ncheck = \"SC2086\"\nfix = \"f\"\n";
    let file = RuleFile::parse(text, Path::new(FOLDER)).unwrap();
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        assert!(cmd.args.iter().any(|arg| arg == "--version"));
        seen.borrow_mut().push(cmd.args.clone());
        Ok(Output { code: Some(0), stdout: b"version: 0.6.0\n".to_vec(), stderr: vec![] })
    };
    let host = Host { run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
    let folder = Path::new(FOLDER);
    let versions = engine_versions(&file, Some(folder), &host, engine_version);
    let check = engine_hits_with(&file.rules[0], Ok(folder), &host, &versions, &|_| Ok(vec!["src/a.sh".into()]));
    assert_eq!(
        availability_with(Engine::ShellCheck, folder, &host, engine_version),
        Availability::NotAvailable { why: MISSING.into() }
    );
    assert_eq!(check, Err(Stop::NotAvailable { why: MISSING.into() }));
    assert_eq!(seen.into_inner().len(), 2, "one probe each, and the rule never ran");
}

#[test]
fn availability_and_a_check_agree_on_runnable_versions() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"E711\"\nfix = \"f\"\n";
    let file = RuleFile::parse(text, Path::new(FOLDER)).unwrap();
    for version in ["ruff 0.16.0\n", "ruff 0.18.0\n", ""] {
        let seen = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| -> Result<Output, ProcError> {
            seen.borrow_mut().push(cmd.args.clone());
            let stdout: &[u8] = if cmd.args.iter().any(|arg| arg == "--version") { version.as_bytes() } else { b"[]" };
            Ok(Output { code: Some(0), stdout: stdout.to_vec(), stderr: vec![] })
        };
        let host = Host { run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
        let folder = Path::new(FOLDER);
        let versions = engine_versions(&file, Some(folder), &host, engine_version);
        let merge = RuffMerge {
            settings_win: SettingsWin::Project,
            found: None,
            settings: vec![],
            stripped: vec![],
            tao: vec![],
            tao_checks: vec![],
        };
        let check = flow_ready(&file.rules[0], Ok(folder), &host, &versions, &|_| Ok(vec![]))
            .and_then(|ready| run_ruff_merged(&file.rules[0], ready, &host, &merge));
        assert_eq!(availability_with(Engine::Ruff, folder, &host, engine_version), Availability::Available);
        assert_eq!(check, Ok(vec![]));
        let commands = seen.into_inner();
        assert!(commands.len() > 2, "expected two probes and a check, got {commands:?}");
        assert!(
            commands
                .iter()
                .any(|args| args.iter().any(|arg| arg == "check") && args.iter().any(|arg| arg == "--select=E711")),
            "ruff check was not run: {commands:?}"
        );
    }
}
