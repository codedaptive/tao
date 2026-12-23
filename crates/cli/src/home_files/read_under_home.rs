//! `read_under_home`: reads a file in a folder under the home folder with the checks `append_under_home` makes for
//! a write.
//! Tested in integration/read_under_home_tests.rs.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Read};
use std::path::Path;

use super::{folder_under_home, same_file};
#[cfg(windows)]
use crate::is_reparse_point::is_reparse_point;
use crate::metadata_refusal::metadata_refusal;
#[cfg(windows)]
use host::OPEN_REPARSE_POINT;
#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

pub(crate) fn read_under_home(home: Option<&Path>, folders: &[&str], file_name: &str) -> Option<String> {
    let folder = folder_under_home(home, folders)?;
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

fn read_options() -> OpenOptions {
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::custom_flags(&mut options, libc::O_NOFOLLOW | libc::O_NONBLOCK);
    #[cfg(windows)]
    std::os::windows::fs::OpenOptionsExt::custom_flags(&mut options, OPEN_REPARSE_POINT);
    options
}
