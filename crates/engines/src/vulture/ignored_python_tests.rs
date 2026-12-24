// codechi:test zut
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use super::ignored_python;
use crate::types::Stop;
use ports::{Oid, RepoError};
use ports_fakes::{FakeRepo, RepoCall};

#[test]
fn ignored_python_cases() {
    let top = Path::new(FAKE_TOP);
    let repo = FakeRepo::new().with_copy(top.into(), Oid("head".into()), vec![], vec![],
        vec!["env/".into(), "empty/".into(), "notes".into(), "file.py".into(), "locked/".into()], vec![]);
    let files = FakeFiles::new().with_file(top.join("env/lib/a.py"), b"")
        .with_file(top.join("locked/a.py"), b"")
        .with_unreadable_folder(top.join("locked"))
        .with_link(top.join("empty/redirect"), "../env");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(ignored_python(top, ports), Ok(vec![(top.join("env"), true), (top.join("file.py"), false)]));
}

#[test]
fn ignored_python_repository_errors() {
    let top = Path::new(FAKE_TOP);
    let files = FakeFiles::new().with_folder(top);
    let repo = crate::fake_copy::fake_copy(&[]).with_failure(RepoCall::IgnoredFolders, RepoError::Unavailable);
    for (name, repo, expected) in [
        ("outside repository", FakeRepo::new(), Ok(vec![])),
        ("cannot list ignored paths", repo, Err(Stop::NotOnPath { program: "git".into() })),
    ] {
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(ignored_python(top, ports), expected, "{name}");
    }
}
