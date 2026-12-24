// codechi:test zut
use super::{run_actionlint, ACTIONLINT};
use crate::check_host::check_host;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::host::Host;
use crate::types::Stop;
use crate::EnginePorts;
use ports::{Output, PathEnv, RepoError};
use ports_fakes::{FakeFiles, FakeProcesses, RepoCall};
use rules::{Engine, RelPath, Rule};
use std::path::Path;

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
