// codechi:test zut
use super::{git_listing, tracked_listed};
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports::{Oid, RevisionEntryKind::File, TrackedEntry, WorkTreeState::*};
use ports_fakes::{FakeRepo, RepoCall};
use std::path::{Path, PathBuf};

#[test]
fn tracked_listed_shares_all_states_with_git_listing() {
    let top = Path::new(FAKE_TOP);
    let entry = |path: &str, state| TrackedEntry { path: path.into(), kind: File, state };
    for (name, tracked, listed) in [
        ("mixed", vec![entry("z", LeftOut), entry("b", CheckedOut), entry("a", Missing)], vec!["b", "new"]),
        ("absent", vec![entry("a", Missing), entry("z", LeftOut)], vec!["new"]),
    ] {
        let repo = FakeRepo::new().with_copy(top.into(), Oid("abc".into()), tracked.clone(), vec!["new".into()], vec![], vec![]);
        let ports = EnginePorts { repo: &repo, ..fake_ports() };
        assert_eq!(tracked_listed(top, ports), Ok(tracked), "{name}");
        assert_eq!(git_listing(top, ports), Ok(listed.into_iter().map(PathBuf::from).collect()), "{name}");
        assert_eq!(repo.calls(RepoCall::TrackedEntries), 1, "{name}");
    }
}
