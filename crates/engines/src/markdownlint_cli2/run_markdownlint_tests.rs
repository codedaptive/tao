// codechi:test zut
use super::{run_markdownlint, MARKDOWNLINT};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{FileError, Output};
use ports_fakes::{FakeFiles, FilesOp};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_markdownlint_failed_look_overrides_options_file() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["a.md"]);
    let files = FakeFiles::new()
        .with_file(folder.join("a.md"), "")
        .with_file(folder.join(".markdownlint-cli2.mjs"), "")
        .with_file(folder.join(".markdownlint.json"), "{}")
        .with_failing_call(FilesOp::ReadInfo, 6, FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let ran = std::cell::Cell::new(false);
        let run = |_: &ports::Cmd| {
            ran.set(true);
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
        };
        let rule = Rule::new("markdown", Engine::Markdownlint, "MD013");
        let got = run_markdownlint(&MARKDOWNLINT, &rule, folder, &Host { run: &run, on_path: &|_| true, ..*host });
        let why = if cfg!(windows) {
            r"C:/work\.markdownlint.json: cctao cannot read it: permission denied; exceptions go in the rule file"
        } else {
            "/work/.markdownlint.json: cctao cannot read it: permission denied; exceptions go in the rule file"
        };
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: why.into() }));
        assert!(!ran.get());
    });
}

#[test]
fn run_markdownlint_failed_look() {
    let folder = Path::new(FAKE_TOP);
    let config = folder.join(".markdownlint.json");
    let repo = fake_copy(&["a.md"]);
    let files = FakeFiles::new().with_file(folder.join("a.md"), "").with_file(&config, "{}")
        .with_failing_call(FilesOp::ReadInfo, 6, FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let ran = std::cell::Cell::new(false);
        let run = |_: &ports::Cmd| {
            ran.set(true);
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
        };
        let rule = Rule::new("markdown", Engine::Markdownlint, "MD013");
        let got = run_markdownlint(&MARKDOWNLINT, &rule, folder, &Host { run: &run, on_path: &|_| true, ..*host });
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: format!(
            "{}: cctao cannot read it: permission denied; exceptions go in the rule file", config.display()
        ) }));
        assert!(!ran.get());
    });
}
