//! ZIT for narrow_paths.rs: a folder entry that is a real folder on disk is kept for an engine whose file type it does
//! not match. The folder is a new temporary one; its parent is the rule file's folder.

use crate::entry::narrow_paths;
use crate::entry::TempDir;
use rules::{Engine, RelPath};

#[test]
fn a_folder_on_disk_is_kept_whatever_its_name() {
    let made = TempDir::write("narrow-paths", "a.py", "x = 1\n").unwrap();
    let folder = made.path.parent().unwrap();
    let name = made.path.file_name().unwrap().to_string_lossy().into_owned();
    let only = [RelPath::new(&name), RelPath::new("README.md")];
    assert_eq!(narrow_paths(Engine::Ruff, folder, &only), vec![RelPath::new(&name)]);
}
