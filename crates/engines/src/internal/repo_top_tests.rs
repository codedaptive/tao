// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::repo_top::repo_top;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use std::path::PathBuf;

#[test]
fn a_nested_folder_resolves_to_its_repository_top() {
    let repo = fake_copy(&[]);
    let nested = PathBuf::from(FAKE_TOP).join("a/b");
    let files = FakeFiles::new().with_folder(&nested);
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(repo_top(&nested, ports), Ok(PathBuf::from(FAKE_TOP)));
}

#[test]
fn an_unresolvable_top_is_named_without_an_exit_code() {
    let repo = fake_copy(&[]);
    let files = FakeFiles::new();
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(
        repo_top(&PathBuf::from(FAKE_TOP), ports),
        Err(Stop::Failed {
            code: None,
            stderr: format!("cannot resolve the repository top {FAKE_TOP}: no such file or folder"),
        })
    );
}

#[test]
fn repo_top_asks_once_per_folder_per_memo() {
    let top = PathBuf::from(FAKE_TOP);
    let (nested, other) = (top.join("a"), top.join("b"));
    let failed_top = || Err(Stop::Failed { code: None, stderr: "not a working copy".into() });
    let rows: [(&str, bool, Result<PathBuf, Stop>); 2] = [
        ("resolved top", false, Ok(top.clone())),
        ("failed top", true, failed_top()),
    ];
    let mut failed = Vec::new();
    for (label, fails, expected) in rows {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            let repo = fake_copy(&[]);
            let repo = if fails { repo.with_failure(RepoCall::Top, RepoError::NotAWorkingCopy) } else { repo };
            let files = FakeFiles::new().with_folder(&top).with_folder(&nested).with_folder(&other);
            let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
            assert_eq!([repo_top(&nested, ports), repo_top(&nested, ports)], [expected.clone(), expected.clone()], "{label}");
            assert_eq!(repo.calls(RepoCall::Top), 1, "{label}: repeated folder");
            assert_eq!(repo_top(&other, ports), expected, "{label}: second folder");
            assert_eq!(repo.calls(RepoCall::Top), 2, "{label}: second folder");
        }));
        if result.is_err() {
            failed.push(label);
        }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
