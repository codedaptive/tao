// codechi:test zut
use super::{run_phpstan, PHPSTAN};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{FileError, Output, PathEnv};
use ports_fakes::{FakeFiles, FakeProcesses, FilesOp};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_phpstan_failed_look() {
    let folder = Path::new(FAKE_TOP);
    let config = folder.join(".phpstan.neon");
    let repo = fake_copy(&["a.php"]);
    let files = FakeFiles::new().with_file(folder.join("a.php"), "").with_file(&config, "")
        .with_failing_call(FilesOp::ReadInfo, 1, FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let ran = std::cell::Cell::new(false);
        let run = |_: &ports::Cmd| {
            ran.set(true);
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
        };
        let rule = Rule::new("php", Engine::Phpstan, "5");
        let got = run_phpstan(&PHPSTAN, &rule, folder, &Host { run: &run, on_path: &|_| true, ..*host });
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: format!(
            "{}: cctao cannot read it: permission denied; exceptions go in the rule file", config.display()
        ) }));
        assert!(!ran.get());
    });
}

#[test]
fn run_phpstan_wrapper_failures() {
    let folder = Path::new(FAKE_TOP);
    for (name, token) in [("empty", None), ("bad%.neon", Some("bad%.neon")), ("phpstan.neon", Some("full"))] {
        let repo = if token.is_none() { fake_copy(&[]) } else { fake_copy(&["a.php"]) };
        let files = FakeFiles::new().with_file(folder.join("a.php"), "").with_file(folder.join(name), "")
            .with_failing_call(FilesOp::WriteNewFile, 1, FileError::Other("full".into()));
        let mut rule = Rule::new("php", Engine::Phpstan, "5");
        rule.config = Some(name.into());
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_phpstan(&PHPSTAN, &rule, folder, host);
            match (token, result) {
                (None, Err(Stop::NoFiles { .. })) => {}
                (Some(token), Err(Stop::Failed { code: None, stderr })) => assert!(stderr.contains(token)),
                (_, other) => panic!("{name}: {other:?}"),
            }
        });
    }
}

#[test]
fn run_phpstan_report_errors() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["a.php"]);
    let files = FakeFiles::new().with_file(folder.join("a.php"), "").with_file(folder.join("phpstan.neon"), "");
    let env = PathEnv { path: Some(folder.into()), pathext: None };
    let program = if cfg!(windows) { "phpstan.exe" } else { "phpstan" };
    let rule = Rule::new("php", Engine::Phpstan, "5");
    for (stderr, no_files) in [(" [ERROR] No files found to analyse.", true), ("", false)] {
        let processes = FakeProcesses::new().with_program(folder.join(program), move |_| {
            Ok(Output { code: Some(1), stdout: b"broken".to_vec(), stderr: stderr.as_bytes().to_vec() })
        });
        let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
        check_host(ports, None, |host| {
            match (no_files, run_phpstan(&PHPSTAN, &rule, folder, host)) {
                (true, Err(Stop::NoFiles { .. })) => assert!(host.raw_chars.get().is_some()),
                (false, Err(Stop::Failed { code: Some(1), stderr })) => assert!(stderr.contains("JSON")),
                (_, other) => panic!("{stderr:?}: {other:?}"),
            }
        });
    }
}

#[test]
fn run_phpstan_refuses_an_oversized_file_list_before_launch() {
    let folder = Path::new(FAKE_TOP);
    let stem = "a".repeat(16_384);
    let paths = [format!("{stem}1.php"), format!("{stem}2.php")];
    let repo = fake_copy(&[&paths[0], &paths[1]]);
    let files = FakeFiles::new()
        .with_file(folder.join("phpstan.neon"), "")
        .with_file(folder.join(&paths[0]), "")
        .with_file(folder.join(&paths[1]), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let host = Host { run: &|_| panic!("two 16,384-character stems exceed 32,767"), ..*host };
        let rule = Rule::new("phpstan", Engine::Phpstan, "5");
        assert_eq!(run_phpstan(&PHPSTAN, &rule, folder, &host), Err(Stop::Failed {
            code: None,
            stderr: "phpstan: could not run: the command line exceeds the 32,767-character limit".into(),
        }));
    });
}
