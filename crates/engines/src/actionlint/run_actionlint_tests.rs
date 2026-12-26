// codechi:test zut
use super::{run_actionlint, ACTIONLINT};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Files, Output, PathEnv, RepoError};
use ports_fakes::{FakeFiles, FakeProcesses, RepoCall};
use rules::{Engine, RelPath, Rule};
use std::path::Path;

#[test]
fn run_actionlint_failed_look() {
    let folder = Path::new(FAKE_TOP);
    let config = folder.join(".github").join("actionlint.yaml");
    let workflow = ".github/workflows/ci.yml";
    let repo = fake_copy(&[workflow]);
    let files = FakeFiles::new().with_file(folder.join(workflow), "").with_file(&config, "")
        .with_failing_call(ports_fakes::FilesOp::ReadInfo, 1, ports::FileError::Other("permission denied".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let ran = std::cell::Cell::new(false);
        let run = |_: &ports::Cmd| {
            ran.set(true);
            Ok(Output { code: Some(0), stdout: b"[]".to_vec(), stderr: vec![] })
        };
        let rule = Rule::new("workflow", Engine::Actionlint, "expression");
        let got = run_actionlint(&ACTIONLINT, &rule, folder, &Host { run: &run, on_path: &|_| true, ..*host });
        let looked = files.resolve_dir(folder).unwrap().join(".github").join("actionlint.yaml");
        assert_eq!(got, Err(Stop::Failed { code: None, stderr: format!(
            "{}: cctao cannot read it: permission denied; exceptions go in the rule file", looked.display()
        ) }));
        assert!(!ran.get());
    });
}

#[test]
fn run_actionlint_failures() {
    let folder = Path::new(FAKE_TOP);
    let workflow = ".github/workflows/ci.yml";
    let files = FakeFiles::new().with_file(folder.join(workflow), "");
    let env = PathEnv { path: Some(folder.into()), pathext: None };
    let program = if cfg!(windows) { "actionlint.exe" } else { "actionlint" };
    let processes = FakeProcesses::new().with_program(folder.join(program), |_| {
        Ok(Output { code: Some(2), stdout: b"broken".to_vec(), stderr: vec![] })
    });
    for (case, only, config) in [
        ("listing", vec![], None),
        ("empty", vec![], None),
        ("outside", vec![RelPath::new("docs")], None),
        ("config", vec![], Some("missing.yaml")),
        ("launch", vec![], None),
        ("report", vec![], None),
    ] {
        let mut repo = if case == "empty" { fake_copy(&[]) } else { fake_copy(&[workflow]) };
        if case == "listing" {
            repo = repo.with_failure(RepoCall::UntrackedEntries, RepoError::Stopped { message: "blocked".into() });
        }
        let mut rule = Rule::new("workflow", Engine::Actionlint, "expression");
        rule.config = config.map(String::from);
        let absent = FakeProcesses::new();
        let programs = if case == "launch" { &absent } else { &processes };
        let ports = EnginePorts { repo: &repo, files: &files, processes: programs, env: &env, ..fake_ports() };
        check_host(ports, None, |host| {
            let result = run_actionlint(&ACTIONLINT, &rule, folder, &Host { only: &only, ..*host });
            assert_eq!(host.raw_chars.get().is_some(), case == "report", "{case}: {result:?}");
            match (case, result) {
                ("listing", Err(Stop::Failed { code: None, stderr })) => assert!(stderr.contains("blocked")),
                ("empty", Err(Stop::NoFiles { why })) => assert!(why.contains("engine")),
                ("outside", Err(Stop::NoFiles { why })) => assert!(why.contains("paths")),
                ("config", Err(Stop::Failed { code: None, stderr })) => assert!(stderr.contains("missing.yaml")),
                ("launch", Err(Stop::NotOnPath { program })) => assert_eq!(program, "actionlint"),
                ("report", Err(Stop::Failed { code: Some(2), stderr })) => assert!(stderr.contains("JSON")),
                (_, other) => panic!("{case}: {other:?}"),
            }
        });
    }
}

#[test]
fn run_actionlint_batches_in_order() {
    let folder = Path::new(FAKE_TOP);
    let long = "a".repeat(17_000);
    let names = [format!(".github/workflows/{long}1.yml"), format!(".github/workflows/{long}2.yml")];
    let repo = crate::fake_copy::fake_copy(&names.each_ref().map(String::as_str));
    let files = FakeFiles::new().with_file(folder.join(&names[0]), "").with_file(folder.join(&names[1]), "");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    check_host(ports, None, |host| {
        let calls = std::cell::Cell::new(0);
        let run = |cmd: &ports::Cmd| {
            let path = &names[calls.get()];
            assert!(cmd.args.ends_with(&["--".into(), path.as_str().into()]), "two 17,000-character names exceed 32,767");
            calls.set(calls.get() + 1);
            let stdout = serde_json::json!({
                "kinds": [{"Name": "expression"}],
                "errors": [{"filepath": path, "kind": "expression", "line": 1, "column": 2, "message": "bad"}]
            }).to_string().into_bytes();
            Ok(ports::Output { code: Some(1), stdout, stderr: vec![] })
        };
        let rule = Rule::new("r", Engine::Actionlint, "expression");
        let hits = run_actionlint(&ACTIONLINT, &rule, folder, &crate::host::Host { run: &run, ..*host }).unwrap();
        assert_eq!(calls.get(), 2);
        assert_eq!(hits.iter().map(|hit| hit.path.as_str()).collect::<Vec<_>>(), names.each_ref().map(String::as_str));
    });
}
