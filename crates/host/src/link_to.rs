use crate::file_error::file_error;
use ports::FileError;
use std::path::Path;

pub(crate) fn link_to(target: &Path, link: &Path) -> Result<(), FileError> {
    if !target.is_absolute() {
        return Err(FileError::Outside);
    }
    let itself = crate::unmarked::unmarked(target);
    let meta = itself.metadata().map_err(file_error)?;
    crate::require_folder_if_marked::require_folder_if_marked(target, meta.is_dir())?;
    crate::refuse_marked_new::refuse_marked_new(link)?;
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink(target, link).map_err(file_error)
    }
    #[cfg(windows)]
    {
        if link.symlink_metadata().is_ok() {
            return Err(FileError::Exists);
        }
        if meta.is_dir() {
            return crate::make_junction::make_junction(&itself, link).map_err(file_error);
        }
        std::fs::hard_link(itself, link).map_err(file_error)
    }
}
