use ports::FileError;

pub(crate) fn config_missing(err: &FileError) -> bool {
    matches!(err, FileError::NotFound | FileError::NotAFolder | FileError::NotAFile)
}
