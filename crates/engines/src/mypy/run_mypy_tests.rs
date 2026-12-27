// codechi:test zut
use super::{run_mypy, MYPY};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::FileError;
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_mypy_config_failures() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["a.py"]);
    let source = || FakeFiles::new().with_file(folder.join("a.py"), "");
    let suppressed = "[mypy]\nignore_errors = True\n";
    for (config, files, name, token) in [
        (Some("own.ini"), source().with_file(folder.join("own.ini"), suppressed), "own.ini", "ignore_errors"),
        (Some("missing.ini"), source(), "missing.ini", "cannot be read"),
        (None, source().with_file(folder.join("mypy.ini"), suppressed)
            .with_failing_call(FilesOp::ResolveDir, 2, FileError::NotFound), "mypy.ini", "ignore_errors"),
    ] {
        let mut rule = Rule::new("types", Engine::Mypy, "assignment");
        rule.config = config.map(String::from);
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_mypy(&MYPY, &rule, folder, host);
            assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
                if stderr.contains(name) && stderr.contains(token)), "{name}: {result:?}");
        });
    }
}

#[test]
fn run_mypy_unreadable_config_fails_before_launch() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["a.py"]);
    let files = FakeFiles::new()
        .with_file(folder.join("a.py"), "")
        .with_file(folder.join("mypy.ini"), b"\xff\xfe");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    let why = if cfg!(windows) {
        r"C:/work\mypy.ini: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    } else {
        "/work/mypy.ini: cctao cannot read it: not UTF-8 text; exceptions go in the rule file"
    };
    check_host(ports, None, |host| {
        let host = Host { run: &|_| panic!("mypy launched with an unreadable mypy.ini"), ..*host };
        let rule = Rule::new("types", Engine::Mypy, "assignment");
        assert_eq!(run_mypy(&MYPY, &rule, folder, &host), Err(Stop::Failed { code: None, stderr: why.into() }));
    });
}

#[test]
fn run_mypy_refuses_an_oversized_file_list_before_launch() {
    let folder = Path::new(FAKE_TOP);
    let stem = "a".repeat(16_384);
    let paths = [format!("{stem}1.py"), format!("{stem}2.py")];
    let repo = fake_copy(&[&paths[0], &paths[1]]);
    let files = FakeFiles::new()
        .with_file(folder.join(&paths[0]), "")
        .with_file(folder.join(&paths[1]), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let host = Host { run: &|_| panic!("two 16,384-character stems exceed 32,767"), ..*host };
        let rule = Rule::new("mypy", Engine::Mypy, "assignment");
        assert_eq!(run_mypy(&MYPY, &rule, folder, &host), Err(Stop::Failed {
            code: None,
            stderr: "mypy: could not run: the command line exceeds the 32,767-character limit".into(),
        }));
    });
}

#[test]
fn run_mypy_explicit_config_nested_unreadable() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["a.py"]);
    let files = FakeFiles::new().with_file(folder.join("a.py"), "").with_file(folder.join("a/b/own.ini"), b"\xff\xfe");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    let mut rule = Rule::new("types", Engine::Mypy, "assignment");
    rule.config = Some("a/b/own.ini".into());
    let expected = if cfg!(windows) {
        r"mypy config a\b\own.ini cannot be read: not UTF-8 text"
    } else {
        "mypy config a/b/own.ini cannot be read: not UTF-8 text"
    };
    check_host(ports, None, |host| {
        assert_eq!(run_mypy(&MYPY, &rule, folder, host), Err(Stop::Failed { code: None, stderr: expected.into() }));
    });
}
