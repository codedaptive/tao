// codechi:test zut
use crate::file_error::file_error;
use ports::FileError;
use std::io::{Error, ErrorKind};

#[test]
fn maps_io_failures() {
    for (kind, expected) in [
        (ErrorKind::NotFound, FileError::NotFound),
        (ErrorKind::AlreadyExists, FileError::Exists),
        (ErrorKind::NotADirectory, FileError::NotAFolder),
        (ErrorKind::IsADirectory, FileError::NotAFile),
        (ErrorKind::PermissionDenied, FileError::Other("denied".into())),
    ] {
        assert_eq!(file_error(Error::new(kind, "denied")), expected, "{kind:?}");
    }
}
