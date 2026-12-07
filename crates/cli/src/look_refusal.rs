//! `look_refusal`: why a path on the way under the home folder is refused, from what a look at it found, or None when
//! it may be used. Pure; its unit test is look_refusal_tests.rs.
//!
//! A reparse point comes first: on Windows a symbolic link and a junction are both reparse points, and std cannot
//! tell which reparse tags redirect, so none is trusted. `reparse` is false off Windows, so unix gets the link and
//! kind checks as before.

/// The first refusal that holds: a reparse point, a symbolic link, then the wrong kind (`want_folder` says which kind
/// is wanted); None when none holds.
pub(crate) fn look_refusal(
    want_folder: bool,
    is_symlink: bool,
    is_dir: bool,
    is_file: bool,
    reparse: bool,
) -> Option<&'static str> {
    if reparse {
        return Some("is a reparse point");
    }
    if is_symlink {
        return Some("is a symbolic link");
    }
    if want_folder && !is_dir {
        return Some("is not a folder");
    }
    if !want_folder && !is_file {
        return Some("is not a file");
    }
    None
}
