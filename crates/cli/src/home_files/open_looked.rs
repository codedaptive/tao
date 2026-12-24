use std::fs::{self, File, OpenOptions};
use std::io;
use std::path::Path;

use super::same_file;
#[cfg(windows)]
use host::{is_reparse_point, OPEN_REPARSE_POINT};
#[cfg(windows)]
use std::os::windows::fs::MetadataExt;

pub(super) fn open_looked(file: &Path, looked: &fs::Metadata) -> io::Result<File> {
    let opened_file = read_options().open(file)?;
    let opened = opened_file.metadata()?;
    #[cfg(windows)]
    if is_reparse_point(opened.file_attributes()) {
        return Err(io::ErrorKind::InvalidInput.into());
    }
    if opened.is_file() && same_file(looked, &opened) {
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
