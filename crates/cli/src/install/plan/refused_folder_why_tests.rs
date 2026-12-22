// codechi:test zut
//! Unit tests for refused_folder_why.rs: the folder, what was found, and the fixed tail.

use std::path::Path;

use super::refused_folder_why;

#[test]
fn refused_folder_why_names_the_folder_and_what() {
    // (folder, what, expected)
    let rows = [
        (
            "/h/.local",
            "is a symbolic link",
            "/h/.local is a symbolic link, not a folder cctao keeps its install record under",
        ),
        (
            "/h/.local/state/cctao",
            "is not a folder",
            "/h/.local/state/cctao is not a folder, not a folder cctao keeps its install record under",
        ),
    ];
    for (folder, what, expected) in rows {
        assert_eq!(refused_folder_why(Path::new(folder), what), expected, "{folder} {what}");
    }
}
