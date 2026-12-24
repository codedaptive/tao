use ports::{FileError, Files};
use std::path::Path;

pub(crate) fn config_held(dir: &Path, files: &dyn Files) -> bool {
    !matches!(
        files.read_info(&dir.join(super::GITLEAKS_CONFIG)),
        Err(FileError::NotFound | FileError::NotAFolder)
    )
}
