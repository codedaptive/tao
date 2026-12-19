use ports::FileError;
use std::io::{Error, ErrorKind};

pub(crate) fn file_error(error: Error) -> FileError {
    match error.kind() {
        ErrorKind::NotFound => FileError::NotFound,
        ErrorKind::AlreadyExists => FileError::Exists,
        ErrorKind::NotADirectory => FileError::NotAFolder,
        ErrorKind::IsADirectory => FileError::NotAFile,
        _ => FileError::Other(error.to_string()),
    }
}
