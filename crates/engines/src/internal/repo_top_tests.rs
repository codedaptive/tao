// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::repo_top::repo_top;
use crate::types::Stop;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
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
