// codechi:test zut
use ports::FileError;
use std::io::{Error, ErrorKind};
use std::path::Path;

#[test]
fn folder_error_maps_only_other_to_folder_unreadable() {
    let path = Path::new("folder");
    for (error, expected) in [
        (FileError::Other("x".into()), FileError::FolderUnreadable(path.to_path_buf())),
        (
            crate::file_error::file_error(Error::from(ErrorKind::PermissionDenied)),
            FileError::FolderUnreadable(path.to_path_buf()),
        ),
        (FileError::NotFound, FileError::NotFound),
        (FileError::Link, FileError::Link),
    ] {
        assert_eq!(crate::folder_error::folder_error(path, error.clone()), expected, "{error:?}");
    }
}
