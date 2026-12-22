use super::file_error_why::file_error_why;
use ports::FileError;

#[test]
fn file_error_why_rows() {
    let rows = [
        (FileError::NotFound, "is not there"),
        (FileError::NotText, "is not text"),
        (FileError::NotAFile, "is not a file"),
        (FileError::NotAFolder, "is not a folder"),
        (FileError::Link, "is a symbolic link"),
        (FileError::Outside, "is outside the folder"),
        (FileError::Exists, "already exists"),
        (FileError::Changed, "changed while read"),
        (FileError::HardLinked, "is hard linked"),
        (FileError::FolderUnreadable("/h/x".into()), "cannot read /h/x"),
        (FileError::Other("Permission denied (os error 13)".into()), "Permission denied (os error 13)"),
    ];
    for (error, expected) in rows {
        assert_eq!(file_error_why(&error), expected, "{error:?}");
    }
}
