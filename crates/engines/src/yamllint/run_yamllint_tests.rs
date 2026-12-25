// codechi:test zut
use super::{run_yamllint, YAMLLINT};
use crate::check_host::check_host;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::not_unicode_path::not_unicode_path;
use crate::types::Stop;
use crate::EnginePorts;
use ports::Oid;
use ports_fakes::{FakeFiles, FakeRepo};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_yamllint_failed_look() {
    let folder = Path::new(FAKE_TOP);
    let config = folder.join(".yamllint");
    let repo = crate::fake_copy::fake_copy(&["a.yaml"]);
    let files = FakeFiles::new().with_file(folder.join("a.yaml"), "").with_file(&config, "")
        .with_failing_call(ports_fakes::FilesOp::ReadInfo, 1, ports::FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let ran = std::cell::Cell::new(false);
        let run = |_: &ports::Cmd| {
            ran.set(true);
            Ok(ports::Output { code: Some(0), stdout: vec![], stderr: vec![] })
        };
        let rule = Rule::new("yaml", Engine::Yamllint, "truthy");
        let got = run_yamllint(&YAMLLINT, &rule, folder, &crate::host::Host { run: &run, on_path: &|_| true, ..*host });
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: format!(
            "{}: cctao cannot read it: permission denied; exceptions go in the rule file", config.display()
        ) }));
        assert!(!ran.get());
    });
}

#[test]
fn run_yamllint_rejects_non_unicode_base() {
    let folder = Path::new(FAKE_TOP).join(not_unicode_path("bad", ""));
    let repo = FakeRepo::new().with_copy(folder.clone(), Oid("head".into()), vec![], vec!["a.yaml".into()], vec![], vec![]);
    let files = FakeFiles::new().with_file(folder.join("a.yaml"), "").with_file(folder.join(".yamllint"), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let rule = Rule::new("yaml", Engine::Yamllint, "truthy");
        let result = run_yamllint(&YAMLLINT, &rule, &folder, host);
        assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
            if stderr.contains(".yamllint") && stderr.contains("UTF-8")), "{result:?}");
    });
}

#[test]
fn run_yamllint_batches_in_order() {
    let folder = Path::new(FAKE_TOP);
    let long = "a".repeat(17_000);
    let names = [format!("{long}1.yaml"), format!("{long}2.yaml")];
    let repo = crate::fake_copy::fake_copy(&names.each_ref().map(String::as_str));
    let files = FakeFiles::new().with_file(folder.join(&names[0]), "").with_file(folder.join(&names[1]), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let calls = std::cell::Cell::new(0);
        let run = |cmd: &ports::Cmd| {
            let path = &names[calls.get()];
            assert!(cmd.args.ends_with(&["--".into(), path.as_str().into()]), "two 17,000-character names exceed 32,767");
            calls.set(calls.get() + 1);
            let stdout = format!("{path}:1:2: [warning] truth value (truthy)\n").into_bytes();
            Ok(ports::Output { code: Some(1), stdout, stderr: vec![] })
        };
        let rule = Rule::new("r", Engine::Yamllint, "truthy");
        let hits = run_yamllint(&YAMLLINT, &rule, folder, &crate::host::Host { run: &run, ..*host }).unwrap();
        assert_eq!(calls.get(), 2);
        assert_eq!(hits.iter().map(|hit| hit.path.as_str()).collect::<Vec<_>>(), names.each_ref().map(String::as_str));
    });
}
