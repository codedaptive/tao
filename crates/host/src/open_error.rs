use crate::file_error::file_error;
use ports::FileError;
use std::io;

pub(crate) fn open_error(error: io::Error) -> FileError {
    match error.raw_os_error() {
        Some(libc::ELOOP | libc::ENOTDIR) => FileError::Link,
        _ => file_error(error),
    }
}
