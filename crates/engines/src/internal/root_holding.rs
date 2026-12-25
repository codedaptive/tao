use crate::failed::failed;
use crate::is_file_at::is_file_at;
use crate::types::Stop;
use crate::unreadable_why::unreadable_why;
use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn root_holding(
    folder: &Path,
    top: Option<&Path>,
    name: &str,
    files: &dyn Files,
) -> Result<Option<PathBuf>, Stop> {
    for dir in folder.ancestors().take_while(|dir| top.is_none_or(|top| dir.starts_with(top))) {
        let file = dir.join(name);
        if is_file_at(files, &file).map_err(|err| failed(unreadable_why(&file, &err)))? {
            return Ok(Some(dir.to_path_buf()));
        }
    }
    Ok(None)
}
