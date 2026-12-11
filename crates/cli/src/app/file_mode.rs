//! `file_mode`: the permission bits a file rewritten by import or restore keeps.

use std::fs;
use std::io;
use std::path::Path;

/// `path`'s permission bits (`mode & 0o777`), so `write_through_temp` puts the file back with the mode it had.
#[cfg(unix)]
pub(crate) fn file_mode(path: &Path) -> io::Result<u32> {
    use std::os::unix::fs::PermissionsExt;
    Ok(fs::metadata(path)?.permissions().mode() & 0o777)
}

/// Off unix 0o644 once `path` is there: `write_through_temp` sets no mode there.
#[cfg(not(unix))]
pub(crate) fn file_mode(path: &Path) -> io::Result<u32> {
    fs::metadata(path).map(|_| 0o644)
}
