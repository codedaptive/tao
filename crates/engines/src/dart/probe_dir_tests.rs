// codechi:test zut
use super::ProbeDir;
use crate::fake_top::FAKE_TOP;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;
use std::path::Path;

#[test]
fn probe_dir_new_cases() {
    let mut failed = Vec::new();
    for (name, written, succeeds) in [
        ("writes files", vec![("pubspec.yaml", "name: probe\n"), ("main.dart", "void main() {}\n")], true),
        ("cleans up after failed write", vec![("good", "data"), ("bad/name", "no")], false),
    ] {
        let result = std::panic::catch_unwind(|| {
            let files = FakeFiles::new();
            let folder = Path::new(FAKE_TOP).ancestors().last().unwrap().join("fake-temp/cctao-dart-probe-0");
            let written: Vec<_> = written.iter().map(|(path, text)| (*path, text.to_string())).collect();
            let probe = ProbeDir::new(&written, &files);
            if succeeds {
                let probe = probe.unwrap();
                assert_eq!(probe.path, folder);
                assert_eq!(files.read_text(&folder.join("pubspec.yaml")).unwrap(), "name: probe\n");
                assert_eq!(files.read_text(&folder.join("main.dart")).unwrap(), "void main() {}\n");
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
