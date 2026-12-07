//! `make_link`: a link in the base copy to an entry of the head. It writes the real filesystem, so it has no unit-test
//! sibling: its proof is the zone integration tests in tests/base_run.rs.

use std::fs;
use std::io;
use std::path::Path;

/// Makes `link` lead to `target`, an absolute path in the head, creating `link`'s missing parent folders first. An
/// empty folder at `link` (what a checkout leaves at a nested repository it does not fill in) is removed first, so
/// the link takes its place; anything else there makes the link fail. On unix the link is a symbolic link. On
/// Windows a folder's link is a junction (`make_junction`) and a file's a hard link, neither needing a special right;
/// a hard link to a file on another volume cannot be made, and that is the error.
pub(crate) fn make_link(target: &Path, link: &Path) -> io::Result<()> {
    if let Some(parent) = link.parent() {
        fs::create_dir_all(parent)?;
    }
    if fs::symlink_metadata(link).is_ok_and(|meta| meta.is_dir()) {
        fs::remove_dir(link)?;
    }
    #[cfg(unix)]
    return std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    return match fs::metadata(target)?.is_dir() {
        true => crate::make_junction::make_junction(target, link),
        false => fs::hard_link(target, link),
    };
}
