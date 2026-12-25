// codechi:test zut
use crate::base_copy_guard::BaseCopyGuard;
use crate::fake_top::FAKE_TOP;
use crate::remove_base_copy::remove_base_copy;
use ports::{FileError, Files};
use ports_fakes::{FakeFiles, FilesOp};
use std::path::{Path, PathBuf};

#[test]
fn failure_names_the_copy_folder() {
    let copy = PathBuf::from(format!("{FAKE_TOP}/copy"));
    let link = Path::new(FAKE_TOP).join("link");
    for (case, files, expected) in [
        ("missing link", FakeFiles::new().with_folder(&copy), Err(if cfg!(windows) {
            "cctao: cannot remove the base copy C:/work/copy: no such file or folder"
        } else {
            "cctao: cannot remove the base copy /work/copy: no such file or folder"
        })),
        ("refused copy", FakeFiles::new().with_link(&link, "copy").with_unreadable_folder(&copy), Err(if cfg!(windows) {
            "cctao: cannot remove the base copy C:/work/copy: permission denied"
        } else {
            "cctao: cannot remove the base copy /work/copy: permission denied"
        })),
        ("removable", FakeFiles::new().with_link(&link, "copy").with_folder(&copy), Ok(())),
    ] {
        let result = remove_base_copy(&copy, std::slice::from_ref(&link), &files);
        assert_eq!(result, expected.map_err(String::from), "{case}");
        assert_eq!(files.read_link_info(&link), Err(FileError::NotFound), "{case}");
    }
}

struct ClosedSink {
    calls: usize,
}

impl std::io::Write for ClosedSink {
    fn write(&mut self, _: &[u8]) -> std::io::Result<usize> {
        self.calls += 1;
        Err(std::io::Error::other("closed"))
    }

    fn flush(&mut self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn guard_writes_a_failed_cleanup_as_one_line() {
    let copy = PathBuf::from(format!("{FAKE_TOP}/copy"));
    let files = FakeFiles::new().with_folder(&copy)
        .with_failing_call(FilesOp::RemoveTempDir, 1, FileError::Other("busy".into()));
    let mut sink: Vec<u8> = Vec::new();
    let mut guard = BaseCopyGuard::new(&files, &mut sink);
    guard.copy = Some(copy);
    drop(guard);
    let expected = if cfg!(windows) {
        &b"cctao: cannot remove the base copy C:/work/copy: busy\n"[..]
    } else {
        &b"cctao: cannot remove the base copy /work/copy: busy\n"[..]
    };
    assert_eq!(sink, expected);
}

#[test]
fn guard_ignores_a_refused_write_of_a_failed_cleanup() {
    let copy = PathBuf::from(format!("{FAKE_TOP}/copy"));
    let files = FakeFiles::new().with_folder(&copy)
        .with_failing_call(FilesOp::RemoveTempDir, 1, FileError::Other("busy".into()));
    let mut sink = ClosedSink { calls: 0 };
    let mut guard = BaseCopyGuard::new(&files, &mut sink);
    guard.copy = Some(copy);
    drop(guard);
    assert!(sink.calls > 0);
}

#[test]
fn a_failed_link_removal_still_removes_the_copy() {
    let mut failed = Vec::new();
    for (case, refused, error) in [("missing link", false, "no such file or folder"), ("refused link", true, "busy")] {
        let result = std::panic::catch_unwind(|| {
            let root = Path::new(FAKE_TOP);
            let copy = root.join("copy");
            let mut files = FakeFiles::new().with_folder(&copy).with_file(root.join("marker"), "outside")
                .with_file(copy.join("owned"), "inside")
                .with_link(copy.join("first"), "../marker").with_link(copy.join("last"), "../marker");
            if refused {
                files = files.with_failing_call(FilesOp::RemoveEntry, 1, FileError::Other("busy".into()));
            }
            let mut sink = Vec::new();
            let mut guard = BaseCopyGuard::new(&files, &mut sink);
            guard.copy = Some(copy.clone());
            guard.links.push(copy.join("first"));
            if !refused { guard.links.push(copy.join("missing")); }
            guard.links.push(copy.join("last"));
            drop(guard);
            assert_eq!(files.read_link_info(&copy), Err(FileError::NotFound), "{case}");
            assert_eq!(files.read_link_info(&copy.join("last")), Err(FileError::NotFound), "{case}");
            assert_eq!(files.read_text(&root.join("marker")).unwrap(), "outside", "{case}");
            let folder = if cfg!(windows) { "C:/work/copy" } else { "/work/copy" };
            assert_eq!(sink, format!("cctao: cannot remove the base copy {folder}: {error}\n").as_bytes(), "{case}");
        });
        if result.is_err() { eprintln!("{case}: FAILED"); failed.push(case); }
        else { eprintln!("{case}: passed"); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
