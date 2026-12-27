// codechi:test zut

use super::manifest_walk;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Cmd, Output};
use ports_fakes::FakeFiles;
use std::cell::{Cell, RefCell};
use std::path::Path;

fn check_walk(root: &str, expected: Result<(), Stop>, calls: &[&str]) {
    let top = Path::new(crate::fake_top::FAKE_TOP);
    let files = FakeFiles::new().with_folder(top).with_folder(top.join("x"));
    let ports = EnginePorts { files: &files, ..crate::fake_ports::fake_ports() };
    let on_top = serde_json::json!({"dependencies": [{"fileSystem": [{"path": top}]}], "targets": []}).to_string();
    let seen = RefCell::new(Vec::new());
    let run = |cmd: &Cmd| {
        let cwd = cmd.cwd.as_deref().unwrap();
        seen.borrow_mut().push(cwd.to_path_buf());
        let stdout = match cwd {
            cwd if cwd == top.join("x") => on_top.as_bytes(),
            cwd if cwd == top && root.is_empty() => on_top.as_bytes(),
            cwd if cwd == top => br#"{"dependencies":[{"sourceControl":[{"identity":"dep"}]}],"targets":[]}"#.as_slice(),
            path => panic!("unexpected dump-package cwd {}", path.display()),
        };
        Ok(Output { code: Some(0), stdout: stdout.to_vec(), stderr: vec![] })
    };
    let on_path = |_: &str| true;
    let host = Host {
        ports, run: &run, on_path: &on_path, raw_chars: &Cell::new(None),
        skipped: &Default::default(), uncertain: &Default::default(), base: None, only: &[], settings: &[],
    };
    let got = manifest_walk(&top.join(root), top, Path::new("/scratch"), &host);
    assert_eq!(seen.into_inner(), calls.iter().map(|path| top.join(path)).collect::<Vec<_>>());
    assert_eq!(got, expected);
}

macro_rules! cases {
    ($( $name:ident => ($root:expr, $expected:expr, $calls:expr) ),+ $(,)?) => {
        $(#[test] fn $name() { check_walk($root, $expected, $calls); })+
    };
}

cases! {
    periphery_tidy_self_dependency => ("", Ok(()), &[""]),
    periphery_tidy_top_local_remote => (
        "x",
        Err(Stop::NotAvailable { why: "the local package . depends on dep, which cctao would have to fetch: cctao never fetches packages, so Periphery cannot build it here".into() }),
        &["x", ""]
    ),
}

#[test]
fn manifest_walk_stops_on_bad_dumps_and_missing_packages() {
    let top = Path::new(crate::fake_top::FAKE_TOP);
    let env = ports::PathEnv { path: Some(top.into()), pathext: None };
    let swift = top.join(if cfg!(windows) { "swift.exe" } else { "swift" });
    for (code, stdout, token) in [
        (2, "bad package", "bad package"),
        (0, "not-json", "not-json"),
        (0, r#"{"dependencies":[{"fileSystem":[{"path":"missing"}]}],"targets":[]}"#, "missing"),
    ] {
        let processes = ports_fakes::FakeProcesses::new().with_program(&swift, move |_| {
            Ok(Output { code: Some(code), stdout: stdout.into(), stderr: vec![] })
        });
        let ports = EnginePorts { processes: &processes, env: &env, ..crate::fake_ports::fake_ports() };
        let result = crate::check_host::check_host(ports, None, |host| manifest_walk(top, top, Path::new("scratch"), host));
        match result {
            Err(Stop::NotAvailable { why }) if token == "missing" => assert!(why.contains("missing")),
            Err(Stop::Failed { code: status, stderr }) if token != "missing" => {
                assert_eq!(status, Some(code));
                assert!(stderr.contains(token), "{stderr}");
            }
            other => panic!("{token}: {other:?}"),
        }
    }
}
