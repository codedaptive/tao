// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::git_listing::git_listing;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::RepoCall;
use std::path::{Path, PathBuf};

#[test]
fn git_listing_asks_git_once_per_memo() {
    let top = Path::new(FAKE_TOP);
    let failure = RepoError::Failed { message: "bad index".into(), exit_status: Some(128) };
    for (name, repo, expected, untracked) in [
        ("listing", fake_copy(&["pkg/new"]), Ok(vec![PathBuf::from("pkg/new")]), 1),
        ("failure", fake_copy(&["pkg/new"]).with_failure(RepoCall::TrackedEntries, failure),
            Err(Stop::Failed { code: Some(128), stderr: "bad index".into() }), 0),
    ] {
        let ports = EnginePorts { repo: &repo, ..fake_ports() };
        assert_eq!(git_listing(top, ports), expected, "{name}: first call");
        assert_eq!(git_listing(top, ports), expected, "{name}: second call");
        assert_eq!(repo.calls(RepoCall::TrackedEntries), 1, "{name}");
        assert_eq!(repo.calls(RepoCall::UntrackedEntries), untracked, "{name}");
    }
}
