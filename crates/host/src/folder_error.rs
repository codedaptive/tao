use ports::FileError;
use std::path::Path;

pub(crate) fn folder_error(path: &Path, error: FileError) -> FileError {
    match error {
        FileError::Other(_) => FileError::FolderUnreadable(path.to_path_buf()),
        error => error,
    }
}
