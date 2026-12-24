use crate::file_error::file_error;
use ports::FileError;
use std::fs::{Metadata, OpenOptions};
use std::io;
#[cfg(unix)]
use std::os::unix::fs::OpenOptionsExt;
#[cfg(windows)]
use std::os::windows::fs::{MetadataExt, OpenOptionsExt};
use std::path::Path;

pub(crate) fn append_file(
    path: &Path,
    bytes: &[u8],
    look: impl FnOnce(&Path) -> io::Result<Metadata>,
) -> Result<(), FileError> {
    crate::refuse_marked_new::refuse_marked_new(path)?;
    if path.parent().is_some_and(Path::is_file) {
        return Err(FileError::NotAFolder);
    }
    let looked = match look(path) {
        Ok(meta) => {
            refuse_link(&meta)?;
            if !meta.is_file() {
                return Err(FileError::NotAFile);
            }
            Some(meta)
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => None,
        Err(error) => return Err(file_error(error)),
    };
    let mut options = OpenOptions::new();
    options.append(true).create_new(looked.is_none());
    #[cfg(unix)]
    options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    #[cfg(windows)]
    options.custom_flags(crate::OPEN_REPARSE_POINT | crate::BACKUP_SEMANTICS);
    let mut file = options.open(path).map_err(|error| {
        #[cfg(unix)]
        if error.raw_os_error() == Some(libc::ELOOP) {
            return FileError::Link;
        }
        file_error(error)
    })?;
    let opened = file.metadata().map_err(file_error)?;
    refuse_link(&opened)?;
    let identity = |meta: &Metadata| crate::file_info_of::file_info_of(meta).identity;
    crate::opened_append_refusal::opened_append_refusal(
        opened.is_file(),
        looked.as_ref().and_then(identity),
        identity(&opened),
    )?;
    crate::write_through::write_through(&mut file, bytes)
}

fn refuse_link(meta: &Metadata) -> Result<(), FileError> {
    #[cfg(windows)]
    if crate::is_reparse_point(meta.file_attributes()) {
        return Err(FileError::Link);
    }
    if meta.is_symlink() {
        return Err(FileError::Link);
    }
    Ok(())
}
