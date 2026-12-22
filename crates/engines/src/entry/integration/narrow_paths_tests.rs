// codechi:test rit
//! Zone integration tests for narrow_paths.rs: a folder entry that is a real folder on disk is kept for ruff, whose file type its name
//! does not match, and ruff is given that folder for a file in it too. The folder is a new temporary one; its
//! parent is the rule file's folder.

use crate::entry::narrow_paths;
use crate::entry::TempDir;
use rules::{Engine, RelPath};

#[test]
fn a_folder_on_disk_is_kept_whatever_its_name() {
    let made = TempDir::write("narrow-paths", "a.py", "x = 1\n").unwrap();
    let folder = made.path.parent().unwrap();
    let name = made.path.file_name().unwrap().to_string_lossy().into_owned();
    let file = format!("{name}/a.py");
    let cases: [(&str, Vec<&str>); 2] = [
        ("the folder stays that folder, the file ruff does not check gives none", vec![&name, "README.md"]),
        ("a file in the folder gives the folder", vec![&file]),
    ];
    for (label, only) in cases {
        let only: Vec<RelPath> = only.iter().map(|path| RelPath::new(path)).collect();
        assert_eq!(narrow_paths(Engine::Ruff, folder, &only), vec![RelPath::new(&name)], "{label}");
    }
}
