// codechi:test zut
use super::StrippedCopy;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;

#[test]
fn stripped_copy_drop() {
    for (name, remove_first, denied) in [
        ("folder and copies", false, false),
        ("folder already gone", true, false),
        ("removal denied", false, true),
    ] {
        let mut files = FakeFiles::new();
        if denied {
            files = files.with_failing_call(ports_fakes::FilesOp::RemoveTempDir, 1, FileError::Other("denied".into()));
        }
        let folder = files.make_temp_dir("ruff-settings").unwrap();
        let path = files.write_new_file(&folder, "0-ruff.toml", b"select = ['E']", None).unwrap();
        let second = files.write_new_file(&folder, "1-ruff.toml", b"line-length = 88", None).unwrap();
        let copy = StrippedCopy { path: path.clone(), folder: folder.clone(), files: &files };
        if remove_first {
            files.remove_temp_dir(&folder).unwrap();
        }
        drop(copy);
        if denied {
            assert!(files.read_info(&folder).is_ok(), "{name}");
            assert_eq!(files.remove_temp_dir(&folder), Ok(()), "{name}");
        }
        assert_eq!(files.read_info(&folder), Err(FileError::NotFound), "{name}");
        assert_eq!(files.read_text(&path), Err(FileError::NotFound), "{name}");
        assert_eq!(files.read_text(&second), Err(FileError::NotFound), "{name}");
    }
}
