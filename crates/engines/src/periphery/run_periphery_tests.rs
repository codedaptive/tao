// codechi:test zut
use super::{run_periphery, PERIPHERY};
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Cmd, FileError, Files, Output, ProcError, RepoError};
use ports_fakes::{FakeFiles, FilesOp, RepoCall};
use rules::{Engine, Rule};
use std::cell::{Cell, RefCell};
use std::path::Path;

fn step(cmd: &Cmd) -> &'static str {
    match cmd.args[0].to_str().unwrap() {
        "package" if cmd.args[3] == "dump-package" => "manifest",
        "package" if cmd.args[3] == "describe" => "describe",
        "build" => "build",
        "scan" => "scan",
        _ => panic!("unexpected command {cmd:?}"),
    }
}

fn reply(action: &str, failure: &str, files: &FakeFiles, store: &str) -> Result<Output, ProcError> {
    match (action, failure) {
        ("scan", "scan") => return Err(ProcError::NotFound { program: "periphery".into() }),
        _ if action == failure => return Ok(Output { code: Some(7), stdout: vec![], stderr: action.into() }),
        ("build", "config write" | "scan" | "malformed") => files.make_dir_all(Path::new(store)).unwrap(),
        _ => {}
    }
    let stdout = if action == "scan" { "invalid-json" } else { r#"{"dependencies":[],"targets":[]}"# };
    Ok(Output { code: Some(0), stdout: stdout.into(), stderr: vec![] })
}

#[test]
fn run_periphery_failed_look_at_package_root() {
    let top = Path::new(FAKE_TOP);
    let folder = top.join("child");
    let repo = fake_copy(&[]);
    let files = FakeFiles::new().with_folder(&folder).with_file(top.join("Package.swift"), "")
        .with_failing_call(FilesOp::ReadInfo, 1, FileError::Other("permission denied".into()));
    let ran = Cell::new(false);
    let run = |_: &Cmd| {
        ran.set(true);
        Err(ProcError::NotFound { program: "swift".into() })
    };
    let host = Host {
        ports: EnginePorts { files: &files, repo: &repo, ..fake_ports() },
        run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let rule = Rule::new("r", Engine::Periphery, "all");
    let got = run_periphery(&PERIPHERY, &rule, &folder, &host);
    let why = if cfg!(windows) {
        r"C:/work\child\Package.swift: cctao cannot read it: permission denied; exceptions go in the rule file"
    } else {
        "/work/child/Package.swift: cctao cannot read it: permission denied; exceptions go in the rule file"
    };
    assert_eq!(got, Err(Stop::Failed { code: None, stderr: why.into() }));
    assert!(!ran.get());
}

#[test]
fn run_periphery_stops_at_the_failed_step() {
    let top = Path::new(FAKE_TOP);
    let store = if cfg!(windows) { r"C:\fake-temp\cctao-periphery-0\build\out" } else { "/fake-temp/cctao-periphery-0/build/out" };
    let rule = Rule::new("r", Engine::Periphery, "all");
    for (failure, calls, code, token) in [
        ("top", "", Some(128), "bad repo"),
        ("scratch", "", None, "scratch denied"),
        ("manifest", "manifest", Some(7), "manifest"),
        ("describe", "manifest describe", Some(7), "describe"),
        ("description write", "manifest describe", None, "describe.json: write denied"),
        ("build", "manifest describe build", Some(7), "build"),
        ("store", "manifest describe build", None, store),
        ("config write", "manifest describe build", None, "periphery.yml: write denied"),
        ("scan", "manifest describe build scan", None, "periphery"),
        ("malformed", "manifest describe build scan", Some(0), "invalid-json"),
    ] {
        let mut repo = fake_copy(&[]);
        if failure == "top" {
            repo = repo.with_failure(RepoCall::Top, RepoError::Failed { message: "bad repo".into(), exit_status: Some(128) });
        }
        let files = FakeFiles::new().with_file(top.join("Package.swift"), "");
        let files = match failure {
            "scratch" => files.with_failing_call(FilesOp::MakeTempDir, 1, FileError::Other("scratch denied".into())),
            "description write" => files.with_failing_call(FilesOp::WriteNewFile, 1, FileError::Other("write denied".into())),
            "config write" => files.with_failing_call(FilesOp::WriteNewFile, 2, FileError::Other("write denied".into())),
            _ => files,
        };
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let seen = RefCell::new(Vec::new());
        let run = |cmd: &Cmd| {
            let action = step(cmd);
            seen.borrow_mut().push(action);
            reply(action, failure, &files, store)
        };
        let host = Host {
            ports, run: &run, on_path: &|_| true, raw_chars: &Cell::new(None),
            skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
        };
        let stop = run_periphery(&PERIPHERY, &rule, top, &host).unwrap_err();
        assert_eq!(seen.borrow().join(" "), calls, "{failure}");
        if failure == "scan" {
            assert_eq!(stop, Stop::NotOnPath { program: "periphery".into() });
            continue;
        }
        let Stop::Failed { code: status, stderr } = stop else { panic!("{failure}: {stop:?}") };
        assert_eq!(status, code, "{failure}");
        assert!(stderr.contains(token), "{failure}: {stderr}");
    }
}
