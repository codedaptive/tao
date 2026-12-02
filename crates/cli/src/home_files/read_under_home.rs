//! `read_under_home`: reads a file in a folder under the home folder with the checks `append_under_home` makes for
//! a write.
//! Tested in integration/read_under_home_tests.rs.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

use super::same_file;

/// The text of `<home>/<folders...>/<file_name>`. `None` when there is no home folder or it is empty, when any of
/// `folders` (each taken under the one before it, the first under the home folder) is missing, a symbolic link
/// (dangling included) or not a folder when it is looked at, when `file_name` is missing, a link or not a regular
/// file, or when the file cannot be read as UTF-8. Nothing is created. A link swapped in at the file after its look is also refused at the open: on
/// unix by `O_NOFOLLOW` (with `O_NONBLOCK` so a FIFO swapped in cannot block it); on Windows by
/// `FILE_FLAG_OPEN_REPARSE_POINT`, which opens the link (symlink or junction) itself, so the handle is not a regular
/// file. A file swapped for another regular file after its look is caught by `same_file` on unix and not on Windows.
/// The home folder itself is not looked at.
pub(crate) fn read_under_home(home: Option<&Path>, folders: &[&str], file_name: &str) -> Option<String> {
    let home = home.filter(|home| !home.as_os_str().is_empty())?;
    let mut folder = home.to_path_buf();
    for name in folders {
        folder.push(name);
        fs::symlink_metadata(&folder).ok().filter(fs::Metadata::is_dir)?;
    }
    let mut text = String::new();
    open_file(&folder.join(file_name)).ok()?.read_to_string(&mut text).ok()?;
    Some(text)
}

/// Opens `file` read-only when it is a regular file looked at and the opened handle is a regular file that
/// `same_file` finds is the one looked at.
fn open_file(file: &Path) -> io::Result<File> {
    let looked = fs::symlink_metadata(file)?;
    if !looked.is_file() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let opened_file = read_options().open(file)?;
    let opened = opened_file.metadata()?;
    if opened.is_file() && same_file(&looked, &opened) {
        Ok(opened_file)
    } else {
        Err(io::ErrorKind::InvalidInput.into())
    }
}

/// Read-only; on unix also `O_NOFOLLOW | O_NONBLOCK`, on Windows `FILE_FLAG_OPEN_REPARSE_POINT` (see
/// `read_under_home`).
fn read_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, FILE_FLAG_OPEN_REPARSE_POINT);
    options
}

/// Win32 `FILE_FLAG_OPEN_REPARSE_POINT`: open a reparse point (a symlink or junction) itself instead of its target.
#[cfg(windows)]
const FILE_FLAG_OPEN_REPARSE_POINT: u32 = 0x0020_0000;
