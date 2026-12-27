// codechi:test zut
use crate::base_checked::base_checked;
use crate::types::CheckedRules;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports::RepoError;
use ports::PathEnv;
use ports_fakes::{FakeFiles, FakeProcesses, RepoCall};
use rules::{Engine, RelPath, Rule, RuleFile, RuleOutcome};
use std::path::{Path, PathBuf};

#[test]
fn no_rules_need_no_base_copy() {
    let file = RuleFile::new(PathBuf::new());
    assert_eq!(base_checked(&file, Path::new(""), &[], "", fake_ports(), &mut std::io::sink()), CheckedRules { runs: vec![], engines: vec![] });
}

#[test]
fn base_place_failures_stop_each_rule() {
    let top = Path::new(FAKE_TOP);
    let mut file = RuleFile::new(top.to_owned());
    file.rules.push(Rule::new("first", Engine::Ruff, "E711"));
    file.rules.push(Rule::new("second", Engine::Ruff, "E712"));
    let outside = if cfg!(windows) {
        r"the rule file's folder C:\work is not in the repository"
    } else {
        "the rule file's folder /work is not in the repository"
    };
    for (root, call, injected, code, expected) in [
        (top.join("kit"), RepoCall::Top, "unexpected lookup", None, outside),
        (top.to_owned(), RepoCall::ResolveRevision, "bad revision", Some(128), "bad revision"),
        (top.to_owned(), RepoCall::Changes, "cannot list renames", Some(1), "cannot list renames"),
    ] {
        let repo = fake_copy(&[]).with_failure(call, RepoError::Failed {
            exit_status: code, message: injected.into(),
        });
        let files = FakeFiles::new().with_folder(top.join("kit"));
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        let checked = base_checked(&file, &root, &[RelPath::new("src")], "HEAD", ports, &mut std::io::sink());
        assert_eq!(checked.runs.len(), 2, "{call:?}");
        for (run, id) in checked.runs.iter().zip(["first", "second"]) {
            assert_eq!(run.outcome, RuleOutcome::Failed {
                rule: id.into(), engine: Engine::Ruff, code,
                stderr: expected.into(),
                errors: Vec::new(),
            }, "{call:?}");
        }
    }
}

#[test]
fn failed_base_copy_cleanup_writes_to_the_supplied_sink() {
    let top = Path::new(FAKE_TOP);
    let mut file = RuleFile::new(top.to_owned());
    file.rules.push(Rule::new("first", Engine::Ruff, "E711"));
    let repo = fake_copy(&[]);
    let files = FakeFiles::new().with_folder(top.join("kit"))
        .with_failing_call(ports_fakes::FilesOp::RemoveTempDir, 1, ports::FileError::Other("busy".into()));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    let mut sink: Vec<u8> = Vec::new();
    base_checked(&file, top, &[], "HEAD", ports, &mut sink);
    let expected = if cfg!(windows) {
        &b"cctao: cannot remove the base copy C:\\fake-temp\\cctao-base-0: busy\n"[..]
    } else {
        &b"cctao: cannot remove the base copy /fake-temp/cctao-base-0: busy\n"[..]
    };
    assert_eq!(sink, expected);
}

#[test]
fn git_absent_fails_each_non_git_rule_and_leaves_git_rules_not_available() {
    let top = Path::new(FAKE_TOP);
    let file = RuleFile::parse("version = 1\n[[rule]]\nid = 'ruff'\nengine = 'ruff'\ncheck = 'E711'\nfix = 'f'\n[[rule]]\nid = 'git'\nengine = 'git'\ncheck = 'test_ratio'\nfix = 'f'\nparams = { max_ratio = 1.5, floor = 40, test_paths = ['t/**'] }\n", top).unwrap();
    let env = PathEnv { path: Some(FAKE_TOP.into()), pathext: None };
    let present = FakeProcesses::new().with_program(top.join(if cfg!(windows) { "git.exe" } else { "git" }), |_| unreachable!());
    let absent = FakeProcesses::new();
    let unavailable = |rule: &str, engine| RuleOutcome::Failed {
        rule: rule.into(), engine, code: None, stderr: "version control unavailable".into(),
        errors: Vec::new(),
    };
    let not_on_path = RuleOutcome::NotAvailable { rule: "git".into(), engine: Engine::Git, why: "git not found on PATH".into() };
    for (name, call, processes, git_rule) in [
        ("top, git absent", RepoCall::Top, &absent, not_on_path.clone()),
        ("revision, git absent", RepoCall::ResolveRevision, &absent, not_on_path.clone()),
        ("revision, git present", RepoCall::ResolveRevision, &present, unavailable("git", Engine::Git)),
    ] {
        let repo = fake_copy(&[]).with_failure(call, RepoError::Unavailable);
        let files = FakeFiles::new().with_folder(top.join("kit"));
        let ports = EnginePorts { repo: &repo, files: &files, processes, env: &env, ..fake_ports() };
        let checked = base_checked(&file, top, &[], "HEAD", ports, &mut std::io::sink());
        let got: Vec<&RuleOutcome> = checked.runs.iter().map(|run| &run.outcome).collect();
        assert_eq!(got, [&unavailable("ruff", Engine::Ruff), &git_rule], "{name}");
    }
}

#[test]
fn base_checked_nested_missing() {
    let repo = Path::new(if cfg!(windows) { r"C:\work" } else { "/work" });
    let mut file = RuleFile::new("a/b".into());
    file.rules.push(Rule::new("first", Engine::Ruff, "E711"));
    let ports = EnginePorts { files: &FakeFiles::new(), ..fake_ports() };
    let checked = base_checked(&file, repo, &[], "HEAD", ports, &mut std::io::sink());
    let expected = if cfg!(windows) {
        r"cannot resolve the folder C:\work\a\b: no such file or folder"
    } else {
        "cannot resolve the folder /work/a/b: no such file or folder"
    };
    assert_eq!(checked.runs[0].outcome, RuleOutcome::Failed {
        rule: "first".into(), engine: Engine::Ruff, code: None, stderr: expected.into(), errors: vec![],
    });
}
