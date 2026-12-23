// codechi:test zut
use super::ScratchDir;
use ports::{FileError, Files};
use ports_fakes::FakeFiles;

#[test]
fn removes_scratch_folder_and_contents() {
    let files = FakeFiles::new();
    let scratch = ScratchDir::new(&files).unwrap();
    let path = scratch.path.clone();
    let file = files.write_new_file(&path, "describe.json", b"{}", None).unwrap();
    drop(scratch);
    assert_eq!(files.read_info(&path), Err(FileError::NotFound));
    assert_eq!(files.read_info(&file), Err(FileError::NotFound));
}

#[test]
fn tolerates_already_removed_folder() {
    let files = FakeFiles::new();
    let scratch = ScratchDir::new(&files).unwrap();
    let path = scratch.path.clone();
    files.remove_temp_dir(&path).unwrap();
    drop(scratch);
    assert_eq!(files.read_info(&path), Err(FileError::NotFound));
}
