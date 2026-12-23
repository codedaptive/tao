use crate::checked_path::checked_path;
use crate::file_error::file_error;
use crate::folder_error::folder_error;
use ports::FileError;
use std::ffi::{CStr, CString, OsStr};
use std::fs::File;
use std::io;
use std::os::fd::{AsRawFd, FromRawFd};
use std::os::unix::ffi::OsStrExt;
use std::path::Path;

pub(crate) fn open_in_folder(folder: &Path, path: &Path) -> Result<File, FileError> {
    let (mut current, names) = checked_path(folder, path)?;
    let mut handle = File::open(&current).map_err(|err| folder_error(&current, file_error(err)))?;
    let Some((last, dirs)) = names.split_last() else {
        return Err(FileError::NotAFile);
    };
    let c_name = |name: &OsStr| CString::new(name.as_bytes()).map_err(|error| file_error(error.into()));
    for name in dirs {
        current.push(name);
        handle = open_at(&handle, &c_name(name)?, libc::O_DIRECTORY).map_err(|err| folder_error(&current, err))?;
    }
    open_at(&handle, &c_name(last)?, libc::O_NONBLOCK)
}

fn open_at(parent: &File, name: &CStr, mode: libc::c_int) -> Result<File, FileError> {
    let flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | mode;
    // SAFETY: parent stays open, name is NUL-terminated and neither mode creates an entry.
    let fd = unsafe { libc::openat(parent.as_raw_fd(), name.as_ptr(), flags) };
    if fd < 0 {
        return Err(crate::open_error::open_error(io::Error::last_os_error()));
    }
    // SAFETY: openat returned a new descriptor whose sole owner is this File.
    Ok(unsafe { File::from_raw_fd(fd) })
}
