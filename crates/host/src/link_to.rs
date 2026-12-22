use crate::file_error::file_error;
use ports::FileError;
use std::path::Path;

pub(crate) fn link_to(target: &Path, link: &Path) -> Result<(), FileError> {
    if !target.is_absolute() {
        return Err(FileError::Outside);
    }
    #[cfg(unix)]
    {
        target.metadata().map_err(file_error)?;
        std::os::unix::fs::symlink(target, link).map_err(file_error)
    }
    #[cfg(windows)]
    {
        let meta = target.metadata().map_err(file_error)?;
        if link.symlink_metadata().is_ok() {
            return Err(FileError::Exists);
        }
        if meta.is_dir() {
            return crate::make_junction::make_junction(target, link).map_err(file_error);
        }
        std::fs::hard_link(target, link).map_err(file_error)
    }
}
