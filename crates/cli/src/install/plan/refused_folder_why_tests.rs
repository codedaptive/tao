// codechi:test zut
use std::path::Path;

use super::refused_folder_why;
use crate::look_why::LookWhy;

#[test]
fn refused_folder_why_names_the_folder_and_what() {
    let rows = [
        (
            "symbolic link",
            "/h/.local",
            LookWhy::SymbolicLink,
            "/h/.local is a symbolic link, not a folder cctao keeps its install record under (override: install_record_through_links)",
        ),
        (
            "reparse point",
            "/h/.local/state",
            LookWhy::ReparsePoint,
            "/h/.local/state is a reparse point, not a folder cctao keeps its install record under (override: install_record_through_links)",
        ),
        (
            "not a folder",
            "/h/.local/state/cctao",
            LookWhy::NotAFolder,
            "/h/.local/state/cctao is not a folder, not a folder cctao keeps its install record under",
        ),
    ];
    for (case, folder, what, expected) in rows {
        assert_eq!(refused_folder_why(Path::new(folder), what), expected, "{case}");
    }
}
