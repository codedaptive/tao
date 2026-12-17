// codechi:test zut
use super::path_from_top;
use std::path::{Path, PathBuf};

#[test]
fn paths_are_rooted_at_the_rule_file_folder() {
    for (folder, path, expected) in [
        ("", "src/a.rs", "src/a.rs"),
        (".", "src/a.rs", "src/a.rs"),
        ("sub", "src/a.rs", "sub/src/a.rs"),
    ] {
        assert_eq!(path_from_top(Path::new(folder), path), PathBuf::from(expected), "folder {folder:?}");
    }
}
