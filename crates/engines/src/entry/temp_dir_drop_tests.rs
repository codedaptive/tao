// codechi:test zut
use super::TempDir;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;

#[test]
fn drop_removes_the_folder_and_its_contents_even_if_already_removed() {
    for already_removed in [false, true] {
        let files = FakeFiles::new();
        let temp = TempDir::write(&files, "config", "first.txt", "first").ok().unwrap();
        let path = temp.path.clone();
        files.write_new_file(&path, "second.txt", b"second", None).unwrap();
        if already_removed {
            files.remove_temp_dir(&path).unwrap();
        }
        drop(temp);
        assert_eq!(files.list(&path), Err(FileError::NotFound), "already removed: {already_removed}");
        for name in ["first.txt", "second.txt"] {
            assert_eq!(files.read_text(&path.join(name)), Err(FileError::NotFound), "{name}, already removed: {already_removed}");
        }
    }
}
