// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::run_in_copy::run_in_copy;
use crate::EnginePorts;
use ports::{PathEnv, RepoError};
use ports_fakes::{FakeFiles, FakeProcesses, RepoCall};
use rules::{Engine, RuleFile, RuleOutcome};
use std::path::Path;

#[test]
fn run_in_copy_fails_non_git_rules_when_git_is_absent_at_the_copy_step() {
    let top = Path::new(FAKE_TOP);
    let copy = top.join("copy");
    let file = RuleFile::parse("version = 1\n[[rule]]\nid = 'ruff'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n[[rule]]\nid = 'git'\nengine = 'git'\ncheck = 'test_ratio'\nfix = 'f'\nparams = { max_ratio = 1.5, floor = 40, test_paths = ['t/**'] }\n", top).unwrap();
    let env = PathEnv { path: Some(FAKE_TOP.into()), pathext: None };
    let present = FakeProcesses::new().with_program(top.join(if cfg!(windows) { "git.exe" } else { "git" }), |_| unreachable!());
    let absent = FakeProcesses::new();
    let unavailable = |rule: &str, engine| RuleOutcome::Failed {
        rule: rule.into(), engine, code: None, stderr: "version control unavailable".into(),
        errors: Vec::new(),
    };
    let not_on_path = RuleOutcome::NotAvailable { rule: "git".into(), engine: Engine::Git, why: "git not found on PATH".into() };
    for (name, processes, git_rule) in [
        ("git absent", &absent, not_on_path),
        ("git present", &present, unavailable("git", Engine::Git)),
    ] {
        let repo = fake_copy(&[]).with_failure(RepoCall::IgnoredFolders, RepoError::Unavailable);
        let files = FakeFiles::new().with_folder(copy.join("kit"));
        let ports = EnginePorts { repo: &repo, files: &files, processes, env: &env, ..fake_ports() };
        let checked = run_in_copy(&file, &copy, Path::new("kit"), &[], "abc123", top, &mut Vec::new(), ports);
        let got: Vec<&RuleOutcome> = checked.runs.iter().map(|run| &run.outcome).collect();
        assert_eq!(got, [&unavailable("ruff", Engine::Ruff), &git_rule], "{name}");
    }
}
