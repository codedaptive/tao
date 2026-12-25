// codechi:test zut
use crate::counted_repo::CountedRepo;
use crate::fake_copy::fake_copy;
use crate::fake_ports::fake_ports;
use crate::fake_top::FAKE_TOP;
use crate::EnginePorts;
use ports_fakes::FakeFiles;
use std::cell::Cell;
use std::path::Path;
use super::shell_files;

#[test]
fn shell_files_cases() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["run", "skip.sh", "missing.sh"]);
    let files = FakeFiles::new().with_file(top.join("run"), b"#!/bin/sh\n")
        .with_file(top.join("skip.sh"), b"#!/bin/python\n");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(shell_files(top, ports), Ok(vec![std::path::PathBuf::from("run")]));
}

#[cfg(not(windows))]
#[test]
fn shell_files_keeps_git_names() {
    let top = Path::new(FAKE_TOP);
    let repo = fake_copy(&["a\\b.sh"]);
    let files = FakeFiles::new().with_file(top.join("a\\b.sh"), b"#!/bin/sh\n");
    let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
    assert_eq!(shell_files(top, ports), Ok(vec![std::path::PathBuf::from("a\\b.sh")]));
}

#[test]
fn checked_out_scripts_require_a_readable_head() {
    use ports::{FileError, Oid, RevisionEntryKind, TrackedEntry, WorkTreeState};
    use ports_fakes::FilesOp;
    use std::path::PathBuf;

    let top = Path::new(FAKE_TOP);
    let tracked = TrackedEntry { path: "checked.sh".into(), kind: RevisionEntryKind::File, state: WorkTreeState::CheckedOut };
    let repo = fake_copy(&[]).with_copy(top.into(), Oid("abc".into()), vec![tracked], vec![], vec![], vec![]);
    for (readable, expected) in [(true, vec![PathBuf::from("checked.sh")]), (false, vec![])] {
        let files = FakeFiles::new().with_file(top.join("checked.sh"), "#!/bin/sh\n");
        let files = if readable { files } else { files.with_failing_call(FilesOp::ReadHead, 1, FileError::NotFound) };
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        assert_eq!(shell_files(top, ports), Ok(expected), "readable: {readable}");
    }
}

#[test]
fn shell_files_reads_the_folder_listing_once() {
    let top = Path::new(FAKE_TOP);
    for (name, folder, listed) in [
        ("top", top.to_path_buf(), &["run"][..]),
        ("below the top", top.join("sub"), &["sub/run", "outside"][..]),
    ] {
        let repo = CountedRepo { inner: fake_copy(listed), listings: Cell::new(0), untracked: Cell::new(0) };
        let files = listed.iter().fold(FakeFiles::new(), |files, path| files.with_file(top.join(path), b"#!/bin/sh\n"));
        let ports = EnginePorts { repo: &repo, files: &files, ..fake_ports() };
        for call in ["first", "second"] {
            assert_eq!(shell_files(&folder, ports), Ok(vec![std::path::PathBuf::from("run")]), "{name}: {call} call");
        }
        assert_eq!(repo.listings.get(), 1, "{name}");
    }
}
