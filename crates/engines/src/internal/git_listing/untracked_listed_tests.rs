// codechi:test zut
use crate::counted_repo::CountedRepo;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::git_listing::untracked_listed;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::RepoCall;
use std::cell::Cell;
use std::path::{Path, PathBuf};

#[test]
fn untracked_listed_asks_git_once_per_memo() {
    for (name, inner, expected) in [
        ("listing", fake_copy(&["pkg/new"]), Ok(vec![PathBuf::from("pkg/new")])),
        ("failure", fake_copy(&["pkg/new"]).with_failure(RepoCall::UntrackedEntries,
            RepoError::Failed { message: "bad status".into(), exit_status: Some(128) }),
            Err(Stop::Failed { code: Some(128), stderr: "bad status".into() })),
    ] {
        let repo = CountedRepo { inner, listings: Cell::new(0), untracked: Cell::new(0) };
        let ports = EnginePorts { repo: &repo, ..fake_ports() };
        assert_eq!(untracked_listed(Path::new(FAKE_TOP), ports), expected, "{name}: first call");
        assert_eq!(untracked_listed(Path::new(FAKE_TOP), ports), expected, "{name}: second call");
        assert_eq!(repo.untracked.get(), 1, "{name}");
        assert_eq!(repo.listings.get(), 0, "{name}");
    }
}
