use crate::config_missing::config_missing;
use crate::held_text::held_text;
use ports::{FileError, FileKind};
use std::path::Path;

pub(crate) fn ignore_text(path: &Path, files: &dyn ports::Files) -> Result<Option<String>, FileError> {
    match files.read_info(path).map(|info| info.kind) {
        Ok(FileKind::Folder) => return Ok(None),
        Ok(FileKind::File) => {}
        Ok(FileKind::Link | FileKind::Other) => return Err(FileError::Other("not a regular file".into())),
        Err(error) if config_missing(&error) => return Ok(None),
        Err(error) => return Err(error),
    }
    held_text(path, files)
}
