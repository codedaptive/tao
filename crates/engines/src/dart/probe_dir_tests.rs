// codechi:test zut
use super::ProbeDir;
use crate::fake_top::FAKE_TOP;
use ports::{FileError, FileKind, Files};
use ports_fakes::{FakeFiles, FilesOp};
use std::path::Path;

#[test]
fn probe_dir_new_cases() {
    let mut failed = Vec::new();
    for (name, written, fail_create, succeeds) in [
        ("empty probe", vec![], false, true),
        ("folder creation fails", vec![], true, false),
        ("writes files", vec![("pubspec.yaml", "name: probe\n"), ("main.dart", "void main() {}\n")], false, true),
        ("cleans up after failed write", vec![("good", "data"), ("bad/name", "no")], false, false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let mut files = FakeFiles::new();
            if fail_create {
                files = files.with_failing_call(FilesOp::MakeTempDir, 1, FileError::Outside);
            }
            let folder = Path::new(FAKE_TOP).ancestors().last().unwrap().join("fake-temp/cctao-dart-probe-0");
            let written: Vec<_> = written.iter().map(|(path, text)| (*path, text.to_string())).collect();
            let probe = ProbeDir::new(&written, &files);
            if succeeds {
                let probe = probe.unwrap();
                assert_eq!(probe.path, folder);
                assert_eq!(files.read_info(&folder).unwrap().kind, FileKind::Folder);
                for (path, text) in written {
                    assert_eq!(files.read_text(&folder.join(path)).unwrap(), text);
                }
            } else {
                assert!(matches!(probe, Err(FileError::Outside)));
                assert_eq!(files.read_info(&folder), Err(FileError::NotFound));
            }
        });
        eprintln!("{name}: {}", if result.is_ok() { "passed" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
