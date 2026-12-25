use crate::config_missing::config_missing;
use crate::held_text::held_text;
use ports::FileKind;
use std::path::Path;

pub(crate) fn ignore_text(path: &Path, files: &dyn ports::Files) -> Result<Option<String>, String> {
    match files.read_info(path).map(|info| info.kind) {
        Ok(FileKind::Folder) => return Ok(None),
        Ok(FileKind::File) => {}
        Ok(FileKind::Link | FileKind::Other) => return Err("not a regular file".to_string()),
        Err(error) if config_missing(&error) => return Ok(None),
        Err(error) => return Err(error.to_string()),
    }
    held_text(path, files).map_err(|error| error.to_string())
}
