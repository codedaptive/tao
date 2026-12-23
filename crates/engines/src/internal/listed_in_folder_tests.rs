// codechi:test zut
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::path::Path;
use crate::listed_in_folder::listed_in_folder;
use crate::types::Stop;
use ports::RepoError;
use ports_fakes::RepoCall;
use rules::RelPath;

#[test]
fn listed_in_folder_states() {
    let top = Path::new(FAKE_TOP);
    let failure = RepoError::Stopped { message: "cancelled".into() };
    let stopped = Err(Stop::Failed { code: None, stderr: "cancelled".into() });
    let not_a_copy = Err(Stop::Failed { code: None, stderr: "not a working copy".into() });
    for (dotgit, repo, expected) in [
        (false, fake_copy(&[]).with_failure(RepoCall::Top, RepoError::NotAWorkingCopy), Ok(None)),
        (true, fake_copy(&[]).with_failure(RepoCall::Top, RepoError::NotAWorkingCopy), not_a_copy),
        (false, fake_copy(&[]).with_failure(RepoCall::Top, failure.clone()), Ok(None)),
        (true, fake_copy(&[]).with_failure(RepoCall::Top, failure.clone()), stopped.clone()),
        (true, fake_copy(&[]).with_failure(RepoCall::TrackedEntries, failure.clone()), stopped.clone()),
        (true, fake_copy(&[]).with_failure(RepoCall::UntrackedEntries, failure), stopped),
        (true, fake_copy(&["a", "a"]), Ok(Some((top.to_owned(), vec![RelPath::new("a")])))),
    ] {
        let files = FakeFiles::new().with_folder(top);
        let files = if dotgit { files.with_folder(top.join(".git")) } else { files };
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(listed_in_folder(top, ports), expected, "dotgit {dotgit}");
    }
}
