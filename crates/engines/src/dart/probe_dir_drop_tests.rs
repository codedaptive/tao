// codechi:test zut
use super::ProbeDir;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;

#[test]
fn probe_dir_drop_cases() {
    let mut failed = Vec::new();
    for (name, remove_first, extra) in [
        ("removes folder", false, None),
        ("already removed", true, None),
        ("removes file added by dart", false, Some("extra.dart")),
    ] {
        let result = std::panic::catch_unwind(|| {
            let files = FakeFiles::new();
            let probe = ProbeDir::new(&[("main.dart", "void main() {}".into())], &files).unwrap();
            let path = probe.path.clone();
            let added = extra.map(|file| files.write_new_file(&path, file, b"void f() {}", None).unwrap());
            if remove_first { files.remove_temp_dir(&path).unwrap(); }
            drop(probe);
            assert_eq!(files.read_info(&path), Err(FileError::NotFound));
            if let Some(file) = added {
                assert_eq!(files.read_info(&file), Err(FileError::NotFound));
            }
        });
        eprintln!("{name}: {}", if result.is_ok() { "passed" } else { "FAILED" });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
