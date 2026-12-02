//! `read_under_home`: reads a file in a folder under the home folder with the checks `append_under_home` makes for
//! a write.
//! Tested in integration/read_under_home_tests.rs.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

use super::same_file;
use crate::metadata_refusal::metadata_refusal;
#[cfg(windows)]
use crate::file_flag_open_reparse_point::FILE_FLAG_OPEN_REPARSE_POINT;
#[cfg(windows)]
use crate::is_reparse_point::is_reparse_point;
#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

/// The text of `<home>/<folders...>/<file_name>`. `None` when there is no home folder or it is empty, when any of
/// `folders` (each taken under the one before it, the first under the home folder) or `file_name` is missing or, when
/// it is looked at, refused by `metadata_refusal`: on Windows a reparse point of any kind (a link, a junction, a cloud
/// placeholder), a symbolic link (dangling included), or not a folder or a regular file as expected; or when the file
/// cannot be read as UTF-8. Nothing is created. A link swapped in at the file after its look is also refused: on unix
/// at the open, by `O_NOFOLLOW` (with `O_NONBLOCK` so a FIFO swapped in cannot block it); on Windows by the handle
/// check, after an open with `FILE_FLAG_OPEN_REPARSE_POINT`, which opens a reparse point itself: the handle is refused
/// again when it is not a regular file or carries the reparse-point attribute. A file swapped for another regular
/// file after its look is caught by `same_file` on unix and not on Windows.
/// The home folder itself is not looked at.
pub(crate) fn read_under_home(home: Option<&Path>, folders: &[&str], file_name: &str) -> Option<String> {
    let home = home.filter(|home| !home.as_os_str().is_empty())?;
    let mut folder = home.to_path_buf();
    for name in folders {
        folder.push(name);
        fs::symlink_metadata(&folder).ok().filter(|looked| metadata_refusal(looked, true).is_none())?;
    }
    let mut text = String::new();
    open_file(&folder.join(file_name)).ok()?.read_to_string(&mut text).ok()?;
    Some(text)
}

/// Opens `file` read-only when the look passes `metadata_refusal` as a file and the opened handle is a regular file
/// (on Windows also no reparse point) that `same_file` finds is the one looked at.
fn open_file(file: &Path) -> io::Result<File> {
    let looked = fs::symlink_metadata(file)?;
    if metadata_refusal(&looked, false).is_some() {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    let opened_file = read_options().open(file)?;
    let opened = opened_file.metadata()?;
    #[cfg(windows)]
    if is_reparse_point(opened.file_attributes()) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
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
