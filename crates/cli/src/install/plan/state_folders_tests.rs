// codechi:test zut
//! Unit tests for state_folders.rs: the folders of the state folder strictly below the home folder, outermost first.

use std::path::Path;

use super::state_folders;

#[test]
fn state_folders_lists_the_folders_below_home_outermost_first() {
    // (case, home, state folder, expected)
    let rows: [(&str, &str, &str, Vec<&str>); 4] = [
        (
            "install paths",
            "/h",
            "/h/.local/state/cctao",
            vec!["/h/.local", "/h/.local/state", "/h/.local/state/cctao"],
        ),
        ("one below", "/h", "/h/state", vec!["/h/state"]),
        ("the home folder itself", "/h", "/h", vec![]),
        ("outside home", "/h", "/x/state", vec![]),
    ];
    for (case, home, state_dir, expected) in rows {
        let expected: Vec<&Path> = expected.into_iter().map(Path::new).collect();
        assert_eq!(state_folders(Path::new(home), Path::new(state_dir)), expected, "{case}");
    }
}
