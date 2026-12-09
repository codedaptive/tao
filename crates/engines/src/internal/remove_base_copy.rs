//! `remove_base_copy`: a base copy and the links made in it, removed. It writes the real filesystem, so it has no
//! unit-test sibling: its proof is the zone integration tests in tests/base_run.rs.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Removes each link of `links`, in order, as a link, never followed, then the folder `copy` (the one holding the
/// base copy) with all it holds (`remove_dir_all` does not follow links either). A link that cannot be removed leaves
/// that folder as it is, so the removal never walks into a folder the link leads to. A failure is the line
/// `cctao: cannot remove the base copy <folder>: <error>` on stderr and nothing else.
pub(crate) fn remove_base_copy(copy: &Path, links: &[PathBuf]) {
    let removed = links.iter().try_for_each(|link| remove_link(link)).and_then(|()| fs::remove_dir_all(copy));
    if let Err(err) = removed {
        eprintln!("cctao: cannot remove the base copy {}: {err}", copy.display());
    }
}

/// Removes the link at `link` itself, read by `symlink_metadata`: on Windows a junction is removed as a folder and a
/// hard link as a file; on unix the symbolic link as a file.
fn remove_link(link: &Path) -> io::Result<()> {
    #[cfg(windows)]
    {
        use std::os::windows::fs::FileTypeExt;
        if fs::symlink_metadata(link)?.file_type().is_symlink_dir() {
            return fs::remove_dir(link);
        }
    }
    fs::remove_file(link)
}
