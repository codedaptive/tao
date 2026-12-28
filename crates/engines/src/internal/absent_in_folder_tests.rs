// codechi:test zut
use super::absent_in_folder::absent_in_folder;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports::{Oid, RevisionEntryKind::File, TrackedEntry, WorkTreeState::*};
use ports_fakes::{FakeFiles, FakeRepo};
use rules::RelPath;
use std::path::Path;

#[test]
fn absent_in_folder_keeps_relative_paths_in_index_order() {
    let top = Path::new(FAKE_TOP);
    let tracked = [
        ("pkg/z.py", LeftOut), ("pkgx/a.py", Missing), ("pkg/src/b.py", CheckedOut),
        ("pkg/dir/", LeftOut), ("pkg/src/a.py", Missing), ("other", LeftOut),
    ].into_iter().map(|(path, state)| TrackedEntry { path: path.into(), kind: File, state }).collect();
    let repo = FakeRepo::new().with_copy(top.into(), Oid("abc".into()), tracked, vec![], vec![], vec![]);
    let files = FakeFiles::new().with_folder(top).with_folder(top.join("pkg"));
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(absent_in_folder(&top.join("pkg"), ports), Ok(vec![
        (RelPath::new("z.py"), LeftOut), (RelPath::new("src/a.py"), Missing),
    ]));
}
