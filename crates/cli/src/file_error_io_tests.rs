use crate::file_error_io::file_error_io;
use ports::FileError;
use std::io::ErrorKind;
use std::path::Path;

#[test]
fn file_error_io_names_the_path_and_maps_the_kind() {
    for (name, error, kind, message) in [
        ("NotFound", FileError::NotFound, ErrorKind::NotFound, "x: no such file or folder"),
        ("Exists", FileError::Exists, ErrorKind::AlreadyExists, "x: already exists"),
        ("NotAFile", FileError::NotAFile, ErrorKind::Other, "x: not a regular file"),
        ("Changed", FileError::Changed, ErrorKind::Other, "x: changed while it was opened"),
        ("Link", FileError::Link, ErrorKind::Other, "x: a link, not followed"),
        ("Outside", FileError::Outside, ErrorKind::Other, "x: outside the folder"),
        ("HardLinked", FileError::HardLinked, ErrorKind::Other, "x: more than one hard link"),
        (
            "FolderUnreadable",
            FileError::FolderUnreadable("parent".into()),
            ErrorKind::Other,
            "x: cannot open folder parent",
        ),
        ("Other", FileError::Other("disk full".into()), ErrorKind::Other, "x: disk full"),
        ("NotText", FileError::NotText, ErrorKind::Other, "x: not UTF-8 text"),
        ("NotAFolder", FileError::NotAFolder, ErrorKind::Other, "x: not a folder"),
    ] {
        let got = file_error_io(Path::new("x"), &error);
        assert_eq!(got.kind(), kind, "{name}");
        assert_eq!(got.to_string(), message, "{name}");
    }
}
