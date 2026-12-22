use crate::checked_path::checked_path;
use crate::file_error::file_error;
use ports::FileError;
use std::ffi::{CString, OsStr};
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
    for name in dirs {
        current.push(name);
        handle = open_at(&handle, name, libc::O_DIRECTORY).map_err(|err| folder_error(&current, err))?;
    }
    open_at(&handle, last, libc::O_NONBLOCK)
}

fn folder_error(path: &Path, error: FileError) -> FileError {
    match error {
        FileError::Other(_) => FileError::FolderUnreadable(path.to_path_buf()),
        error => error,
    }
}

fn open_at(parent: &File, name: &OsStr, mode: libc::c_int) -> Result<File, FileError> {
    let name = CString::new(name.as_bytes()).map_err(|error| file_error(error.into()))?;
    let flags = libc::O_RDONLY | libc::O_NOFOLLOW | libc::O_CLOEXEC | mode;
    // SAFETY: parent stays open, name is NUL-terminated and neither mode creates an entry.
    let fd = unsafe { libc::openat(parent.as_raw_fd(), name.as_ptr(), flags) };
    if fd < 0 {
        return Err(crate::open_error::open_error(io::Error::last_os_error()));
    }
    // SAFETY: openat returned a new descriptor whose sole owner is this File.
    Ok(unsafe { File::from_raw_fd(fd) })
}
