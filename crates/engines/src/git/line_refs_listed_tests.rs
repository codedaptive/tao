// codechi:test zut
use super::line_refs_listed;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use ports_fakes::{FakeFiles, RepoCall};
use rules::RelPath;
use std::path::Path;

#[test]
fn line_refs_listed_states() {
    use ports::WorkTreeState::{CheckedOut, LeftOut};
    use ports::{Oid, RevisionEntryKind, TrackedEntry};
    let top = Path::new(FAKE_TOP);
    let tracked = [("z.txt", CheckedOut), ("b.txt", LeftOut), ("a.txt", CheckedOut)]
        .into_iter()
        .map(|(path, state)| TrackedEntry { path: path.into(), kind: RevisionEntryKind::File, state })
        .collect();
    let not_a_copy = Err(Stop::Failed { code: None, stderr: "not a working copy".into() });
    for (dotgit, repo, expected) in [
        (true, fake_copy(&[]).with_failure(RepoCall::Top, RepoError::NotAWorkingCopy), not_a_copy.clone()),
        (false, fake_copy(&[]).with_failure(RepoCall::Top, RepoError::NotAWorkingCopy), not_a_copy),
        (true, fake_copy(&["b.txt", "a.txt"]), Ok(vec![RelPath::new("a.txt"), RelPath::new("b.txt")])),
        (
            true,
            fake_copy(&[]).with_copy(top.into(), Oid("abc".into()), tracked, vec![], vec![], vec![]),
            Ok(vec![RelPath::new("a.txt"), RelPath::new("z.txt")]),
        ),
    ] {
        let files = FakeFiles::new().with_folder(top)
            .with_file(top.join("z.txt"), b"")
            .with_file(top.join("b.txt"), b"")
            .with_file(top.join("a.txt"), b"");
        let files = if dotgit { files.with_folder(top.join(".git")) } else { files };
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(line_refs_listed(top, ports), expected, "dotgit {dotgit}");
    }
}
