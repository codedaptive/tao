// codechi:test zut
use crate::base_checked::base_checked;
use crate::types::CheckedRules;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use rules::{Engine, RelPath, Rule, RuleFile, RuleOutcome};
use std::path::{Path, PathBuf};

#[test]
fn no_rules_need_no_base_copy() {
    let file = RuleFile::new(PathBuf::new());
    assert_eq!(base_checked(&file, Path::new(""), &[], "", fake_ports()), CheckedRules { runs: vec![], engines: vec![] });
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
        let checked = base_checked(&file, &root, &[RelPath::new("src")], "HEAD", ports);
        assert_eq!(checked.runs.len(), 2, "{call:?}");
        for (run, id) in checked.runs.iter().zip(["first", "second"]) {
            assert_eq!(run.outcome, RuleOutcome::Failed {
                rule: id.into(), engine: Engine::Ruff, code,
                stderr: expected.into(),
            }, "{call:?}");
        }
    }
}
