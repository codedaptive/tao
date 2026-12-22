// codechi:test zut
use super::StrippedCopy;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;

#[test]
fn stripped_copy_drop() {
    for (name, remove_first) in [("folder and copies", false), ("folder already gone", true)] {
        let files = FakeFiles::new();
        let folder = files.make_temp_dir("ruff-settings").unwrap();
        let path = files.write_new_file(&folder, "0-ruff.toml", b"select = ['E']", None).unwrap();
        let second = files.write_new_file(&folder, "1-ruff.toml", b"line-length = 88", None).unwrap();
        let copy = StrippedCopy { path: path.clone(), folder: folder.clone(), files: &files };
        if remove_first {
            files.remove_temp_dir(&folder).unwrap();
        }
        drop(copy);
        assert_eq!(files.read_info(&folder), Err(FileError::NotFound), "{name}");
        assert_eq!(files.read_text(&path), Err(FileError::NotFound), "{name}");
        assert_eq!(files.read_text(&second), Err(FileError::NotFound), "{name}");
    }
}
