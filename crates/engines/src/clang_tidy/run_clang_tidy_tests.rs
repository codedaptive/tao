// codechi:test zut
use super::{run_clang_tidy, CLANG_TIDY};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Cmd, Output, ProcError, RepoError};
use ports_fakes::{FakeFiles, RepoCall};
use rules::RuleFile;
use std::cell::Cell;
use std::path::Path;

#[test]
fn run_clang_tidy_scopes_sources_and_stops_on_failure() {
    let folder = Path::new(FAKE_TOP);
    let file = RuleFile::parse(r#"version = 1
[[rule]]
id = "branches"
engine = "clang-tidy"
check = "bugprone-branch-clone"
paths = ["keep.*"]
fix = "f"
"#, folder).unwrap();
    let paths = ["skip.cpp", "keep.c", "keep.h"];
    let files = paths.iter().fold(FakeFiles::new().with_folder(folder), |fs, path| fs.with_file(folder.join(path), ""));
    let stem = "a".repeat(16_384);
    let long = [format!("keep.{stem}1.c"), format!("keep.{stem}2.c")];
    let files = files.with_file(folder.join(&long[0]), "").with_file(folder.join(&long[1]), "");
    for (label, repo, launch, calls, expected) in [
        (
            "two 16,384-character stems exceed 32,767", fake_copy(&[&long[0], &long[1]]), true, 0,
            Err(Stop::Failed {
                code: None,
                stderr: "clang-tidy: could not run: the command line exceeds the 32,767-character limit".into(),
            }),
        ),
        (
            "listing failed",
            fake_copy(&paths).with_failure(RepoCall::TrackedEntries, RepoError::Stopped { message: "blocked".into() }),
            true, 0, Err(Stop::Failed { code: None, stderr: "blocked".into() }),
        ),
        ("mixed paths", fake_copy(&paths), true, 1, Ok(vec![])),
        ("launch failed", fake_copy(&paths), false, 1, Err(Stop::NotOnPath { program: "clang-tidy".into() })),
    ] {
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let seen = Cell::new(0);
        let run = |cmd: &Cmd| {
            seen.set(seen.get() + 1);
            assert_eq!(&cmd.args[4..], &[folder.join("keep.c").into_os_string()], "{label}");
            if !launch {
                return Err(ProcError::NotFound { program: cmd.program.clone() });
            }
            Ok(Output { code: Some(0), stdout: vec![], stderr: vec![] })
        };
        check_host(ports, None, |host| {
            let result = run_clang_tidy(&CLANG_TIDY, &file.rules[0], folder, &Host { run: &run, ..*host });
            assert_eq!(result, expected, "{label}");
            assert_eq!(seen.get(), calls, "{label}");
            assert_eq!(host.raw_chars.get().is_some(), expected.is_ok(), "{label}");
        });
    }
}
