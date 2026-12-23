use crate::file_error_io::file_error_io;
use ports::FileError;
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn file_error_io_names_the_path_and_maps_the_kind() {
    for (error, kind, message) in [
        (FileError::NotFound, ErrorKind::NotFound, "x: no such file or folder"),
        (FileError::Exists, ErrorKind::AlreadyExists, "x: already exists"),
        (FileError::NotAFile, ErrorKind::Other, "x: not a regular file"),
    ] {
        let got = file_error_io(Path::new("x"), &error);
        assert_eq!(got.kind(), kind, "{error}");
        assert_eq!(got.to_string(), message, "{error}");
    }
}
