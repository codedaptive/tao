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
    let host = Host { ports, run: &run, on_path: &on_path, raw_chars: &Cell::new(None), skipped: &Default::default(), base: None, only: &[] };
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
