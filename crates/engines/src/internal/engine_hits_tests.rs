// codechi:test zut
use crate::engine_hits::engine_hits;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::{Hit, Stop};
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use procio::{Cmd, Output, ProcError};
use rules::{Engine, RuleFile};
use std::cell::{Cell, RefCell};
use std::ffi::OsString;
use std::path::Path;

const FOLDER: &str = "/no/such/engines-zut-folder";

pub(crate) fn hits_of(engine: &str, check: &str, on_path: bool) -> (Result<Vec<Hit>, Stop>, Vec<OsString>) {
    hits_in(engine, check, on_path, fake_ports(), Path::new(FOLDER))
}

fn hits_in(
    engine: &str, check: &str, on_path: bool, ports: EnginePorts<'_>, folder: &Path,
) -> (Result<Vec<Hit>, Stop>, Vec<OsString>) {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n");
    let file = RuleFile::parse(&text, folder).unwrap();
    let ran = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| -> Result<Output, ProcError> {
        ran.borrow_mut().push(cmd.program.clone());
        Ok(Output { code: Some(2), stdout: b"garbage".to_vec(), stderr: Vec::new() })
    };
    let lookup = |_: &str| on_path;
    let skipped = Default::default();
    let host = Host {
        ports, run: &run, on_path: &lookup, raw_chars: &Cell::new(None),
        skipped: &skipped, uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = crate::ruff::hits_without_settings(&file.rules[0], Ok(folder), &host);
    (got, ran.into_inner())
}

fn hits_without_folder(engine: &str, check: &str, on_path: bool) -> Result<Vec<Hit>, Stop> {
    let text = format!("version = 1\n[[rule]]\nid = \"r\"\nengine = \"{engine}\"\ncheck = \"{check}\"\nfix = \"f\"\n");
    let file = RuleFile::parse(&text, Path::new(FOLDER)).unwrap();
    let run = |_: &Cmd| -> Result<Output, ProcError> { panic!("nothing runs without a folder") };
    let lookup = |_: &str| on_path;
    let unresolved = Stop::Failed { code: None, stderr: "no folder".to_string() };
    engine_hits(&file.rules[0], Err(&unresolved), &Host {
        ports: crate::fake_ports::fake_ports(),
        run: &run, on_path: &lookup, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    }, &[])
}

#[test]
fn an_unresolved_folder_fails_an_available_engine() {
    let got = hits_without_folder("ruff", "E711", true);
    assert_eq!(got, Err(Stop::Failed { code: None, stderr: "no folder".to_string() }));
}

#[test]
fn an_unresolved_folder_leaves_absent_engines_and_tessera_not_available() {
    assert_eq!(hits_without_folder("swiftlint", "force_cast", false), not_on_path("swiftlint"));
    assert_eq!(
        hits_without_folder("ting", "slop", true),
        not_available(&format!("no adapter for {} in this build", Engine::Tessera.name()))
    );
}

/// The stop of an engine not available for a reason other than a program missing from PATH.
pub(crate) fn not_available(why: &str) -> Result<Vec<Hit>, Stop> {
    Err(Stop::NotAvailable { why: why.to_string() })
}

/// The stop of an engine whose `program` is not on PATH.
fn not_on_path(program: &str) -> Result<Vec<Hit>, Stop> {
    Err(Stop::NotOnPath { program: program.to_string() })
}

#[test]
fn an_absent_engine_is_not_on_path_naming_unavailables_program_and_nothing_runs() {
    let cases = [
        ("clippy", "clippy::bool_comparison", "cargo-clippy"),
        ("swiftlint", "force_cast", "swiftlint"),
        ("ruff", "E711", "ruff"),
        ("ast-grep", "rules/x.yml", "ast-grep"),
    ];
    for (engine, check, program) in cases {
        let (got, ran) = hits_of(engine, check, false);
        assert_eq!(got, not_on_path(program), "{engine}");
        assert!(ran.is_empty(), "{engine} ran {ran:?}");
    }
}

#[test]
fn tessera_is_not_available_even_with_everything_on_path_and_runs_nothing() {
    let (got, ran) = hits_of("ting", "slop", true);
    assert_eq!(got, not_available(&format!("no adapter for {} in this build", Engine::Tessera.name())));
    assert!(ran.is_empty(), "ran {ran:?}");
}

#[test]
fn ruff_and_swiftlint_go_to_their_flows() {
    let repo = fake_copy(&["A.swift"]);
    let files = FakeFiles::new().with_folder(FAKE_TOP).with_file(Path::new(FAKE_TOP).join("A.swift"), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    for program in ["ruff", "swiftlint"] {
        let (got, ran) = hits_in(program, "E711", true, ports, Path::new(FAKE_TOP));
        assert_eq!(ran, vec![OsString::from(program)]);
        assert!(matches!(got, Err(Stop::Failed { code: Some(2), .. })), "{program}: {got:?}");
    }
}
