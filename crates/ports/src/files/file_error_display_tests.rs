// codechi:test zut
use super::FileError::*;

#[test]
fn file_error_display() {
    for (error, expected) in [
        (NotFound, "no such file or folder"),
        (NotText, "not UTF-8 text"),
        (NotAFile, "not a regular file"),
        (NotAFolder, "not a folder"),
        (Link, "a link, not followed"),
        (Outside, "outside the folder"),
        (Exists, "already exists"),
        (Other("disk error".into()), "disk error"),
    ] {
        assert_eq!(error.to_string(), expected, "{error:?}");
    }
}
