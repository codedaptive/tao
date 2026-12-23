// codechi:test zut
use super::TempFile;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;

#[test]
fn drop_removes_the_file_even_if_already_removed() {
    for already_removed in [false, true] {
        let files = FakeFiles::new();
        let temp = TempFile::write(&files, "config", "txt", "text").ok().unwrap();
        let path = temp.path.clone();
        if already_removed {
            files.remove_temp_file(&path).unwrap();
        }
        drop(temp);
        assert_eq!(files.read_text(&path), Err(FileError::NotFound), "already removed: {already_removed}");
    }
}
