use ports::FileError;
use std::io;
use std::path::Path;

pub(crate) fn file_error_io(path: &Path, error: &FileError) -> io::Error {
    let kind = match error {
        FileError::NotFound => io::ErrorKind::NotFound,
        FileError::Exists => io::ErrorKind::AlreadyExists,
        _ => io::ErrorKind::Other,
    };
    io::Error::new(kind, format!("{}: {error}", path.display()))
}
