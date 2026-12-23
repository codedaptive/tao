// codechi:test zut
use ports::FileError;
use std::ffi::OsString;
use std::path::{Path, PathBuf, MAIN_SEPARATOR_STR};

#[test]
fn require_folder_if_marked_checks_the_path_marker() {
    let mut marked = OsString::from("x");
    marked.push(MAIN_SEPARATOR_STR);
    let mut dot = marked.clone();
    dot.push(".");
    for (path, is_dir, expected) in [
        (PathBuf::from(&marked), false, Err(FileError::NotAFolder)),
        (PathBuf::from(&marked), true, Ok(())),
        (PathBuf::from(&dot), false, Err(FileError::NotAFolder)),
        (PathBuf::from("x"), false, Ok(())),
    ] {
        assert_eq!(crate::require_folder_if_marked::require_folder_if_marked(Path::new(&path), is_dir), expected, "{path:?} is_dir={is_dir}");
    }
}
