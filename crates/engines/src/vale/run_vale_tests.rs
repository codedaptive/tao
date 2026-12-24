// codechi:test zut
use super::{run_vale, VALE};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{FileError, Output, PathEnv, RepoError};
use ports_fakes::{FakeFiles, FakeProcesses, FilesOp, RepoCall};
use rules::{Engine, Rule};
use std::path::Path;

#[test]
fn run_vale_source_stops() {
    let folder = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_folder(folder);
    let broken = fake_copy(&[]).with_failure(RepoCall::TrackedEntries, RepoError::Unavailable);
    for (repo, expected) in [
        (broken, Stop::NotOnPath { program: "git".into() }),
        (fake_copy(&[]), Stop::NoFiles { why: "no file its engine checks".into() }),
    ] {
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        check_host(ports, None, |host| {
            let rule = Rule::new("prose", Engine::Vale, "Vale.Spelling");
            assert_eq!(run_vale(&VALE, &rule, folder, host), Err(expected));
        });
    }
}

#[test]
fn run_vale_resolves_probe_config_before_wrapper_failure() {
    let folder = Path::new(FAKE_TOP);
    let repo = fake_copy(&["guide.md"]);
    let files = FakeFiles::new().with_file(folder.join("guide.md"), "")
        .with_file(folder.join("real.ini"), "").with_link(folder.join("alias.ini"), "real.ini")
        .with_failing_call(FilesOp::WriteNewFile, 1, FileError::Other("full".into()));
    let env = PathEnv { path: Some(folder.into()), pathext: None };
    let program = if cfg!(windows) { "vale.exe" } else { "vale" };
    let processes = FakeProcesses::new().with_program(folder.join(program), move |cmd| {
        assert_eq!(cmd.args[2], "ls-config");
        let path = cmd.args[1].to_str().unwrap().strip_prefix("--config=").unwrap();
        assert_eq!(Path::new(path), folder.join("real.ini"));
        Ok(Output { code: Some(0), stdout: br#"{"RootINI":"","GBaseStyles":["Vale"]}"#.to_vec(), stderr: vec![] })
    });
    let mut rule = Rule::new("prose", Engine::Vale, "Vale.Spelling");
    rule.config = Some("alias.ini".into());
    let ports = EnginePorts { repo: &repo, files: &files, processes: &processes, env: &env, ..fake_ports() };
    check_host(ports, None, |host| {
        let result = run_vale(&VALE, &rule, folder, host);
        assert!(matches!(&result, Err(Stop::Failed { code: None, stderr })
            if stderr.contains("wrapper") && stderr.contains("full")), "{result:?}");
    });
}

#[test]
fn run_vale_batches_in_order() {
    let folder = Path::new(FAKE_TOP);
    let long = "a".repeat(17_000);
    let names = [format!("{long}1.md"), format!("{long}2.md")];
    let repo = crate::fake_copy::fake_copy(&names.each_ref().map(String::as_str));
    let files = FakeFiles::new().with_file(folder.join(&names[0]), "").with_file(folder.join(&names[1]), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let calls = std::cell::Cell::new(0);
        let run = |cmd: &ports::Cmd| {
            if cmd.args.last().unwrap() == "ls-config" {
                let stdout = br#"{"RootINI":"","GBaseStyles":["Vale"]}"#.to_vec();
                return Ok(Output { code: Some(0), stdout, stderr: vec![] });
            }
            let path = &names[calls.get()];
            assert!(cmd.args.ends_with(&["--".into(), path.as_str().into()]), "two 17,000-character names exceed 32,767");
            calls.set(calls.get() + 1);
            let stdout = serde_json::json!({
                (path): [{"Check": "Vale.Spelling", "Line": 1, "Span": [1, 2], "Message": "bad"}]
            }).to_string().into_bytes();
            Ok(ports::Output { code: Some(1), stdout, stderr: vec![] })
        };
        let rule = Rule::new("r", Engine::Vale, "Vale.Spelling");
        let hits = run_vale(&VALE, &rule, folder, &crate::host::Host { run: &run, ..*host }).unwrap();
        assert_eq!(calls.get(), 2);
        assert_eq!(hits.iter().map(|hit| hit.path.as_str()).collect::<Vec<_>>(), names.each_ref().map(String::as_str));
    });
}
