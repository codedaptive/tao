//! Availability through a fake host: tested and newer ruff run, older and unreadable versions do not, absent engines
//! keep their whys, and availability agrees with a rule check for older and newer versions.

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

/// The why of ruff 0.16.0, outside ruff's tested line 0.17.
fn untested_ruff() -> String {
    format!(
        concat!(
            "ruff 0.16.0 is not a version cctao {} was tested with (0.17); ",
            "install one of those, or a cctao tested with 0.16.0"
        ),
        env!("CARGO_PKG_VERSION")
    )
}

#[test]
fn availability_with_rows() {
    let cases = [
        ("tested", Engine::Ruff, true, Some(0), "ruff 0.17.4\n", Availability::Available, 1),
        ("newer", Engine::Ruff, true, Some(0), "ruff 0.18.0\n", Availability::Available, 1),
        (
            "untested",
            Engine::Ruff,
            true,
            Some(0),
            "ruff 0.16.0\n",
            Availability::NotAvailable { why: untested_ruff() },
            1,
        ),
        (
            "probe fails",
            Engine::Ruff,
            true,
            Some(2),
            "ruff 0.17.4\n",
            Availability::NotAvailable { why: "cannot read ruff's version, so cctao cannot tell it was tested".into() },
            1,
        ),
        (
            "probe prints nothing",
            Engine::Ruff,
            true,
            Some(0),
            "",
            Availability::NotAvailable { why: "cannot read ruff's version, so cctao cannot tell it was tested".into() },
            1,
        ),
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
            Availability::NotAvailable { why: format!("no adapter for {} in this build", Engine::Tessera.name()) },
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
fn availability_and_a_check_agree_on_an_untested_engine() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"E711\"\nfix = \"f\"\n";
    let file = RuleFile::parse(text, Path::new(FOLDER)).unwrap();
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        seen.borrow_mut().push(cmd.args.clone());
        Ok(Output { code: Some(0), stdout: b"ruff 0.16.0\n".to_vec(), stderr: vec![] })
    };
    let host = Host { run: &run, on_path: &|_| true, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
    let folder = Path::new(FOLDER);
    let versions = engine_versions(&file, Some(folder), &host, engine_version);
    let check = engine_hits_with(&file.rules[0], Ok(folder), &host, &versions, &|_| Ok(vec![]));
    assert_eq!(
        availability_with(Engine::Ruff, folder, &host, engine_version),
        Availability::NotAvailable { why: untested_ruff() }
    );
    assert_eq!(check, Err(Stop::NotAvailable { why: untested_ruff() }));
    assert_eq!(seen.into_inner().len(), 2, "one probe each, and the rule never ran");
}

#[test]
fn availability_and_a_check_agree_on_a_newer_engine() {
    let text = "version = 1\n[[rule]]\nid = \"r\"\nengine = \"ruff\"\ncheck = \"E711\"\nfix = \"f\"\n";
    let file = RuleFile::parse(text, Path::new(FOLDER)).unwrap();
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        seen.borrow_mut().push(cmd.args.clone());
        let stdout: &[u8] = if cmd.args.iter().any(|arg| arg == "--version") { b"ruff 0.18.0\n" } else { b"[]" };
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
