// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::repo_top_or_none::repo_top_or_none;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use std::path::Path;

#[test]
fn repo_top_or_none_states() {
    let top = Path::new(FAKE_TOP);
    let folder = &top.join("src/pkg");
    let files = || FakeFiles::new().with_folder(folder);
    let outside = || fake_copy(&[]).with_failure(RepoCall::Top, RepoError::NotAWorkingCopy);
    let stopped = || Err(Stop::Failed { code: None, stderr: "not a working copy".into() });
    let mut failed = Vec::new();
    for (name, repo, files, expected) in [
        ("working copy", fake_copy(&[]), files(), Ok(Some(top.to_owned()))),
        ("no .git", outside(), files(), Ok(None)),
        ("local .git", outside(), files().with_folder(folder.join(".git")), stopped()),
        ("dangling .git", outside(), files().with_link(folder.join(".git"), "missing"), stopped()),
        ("ancestor .git", outside(), files().with_folder(top.join(".git")), stopped()),
    ] {
        let row = std::panic::catch_unwind(move || {
            let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
            assert_eq!(repo_top_or_none(folder, ports), expected);
        });
        if row.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
