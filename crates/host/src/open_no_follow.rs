use crate::file_error::file_error;
use crate::open_in_folder::open_in_folder;
use crate::unmarked::unmarked;
use ports::{FileError, FileInfo};
use std::fs::File;
use std::path::Path;

pub(crate) fn open_no_follow(
    folder: &Path,
    path: &Path,
    look: impl Fn(&Path) -> Result<FileInfo, FileError>,
) -> Result<File, FileError> {
    let file = match open_in_folder(folder, &unmarked(path)) {
        Err(FileError::Link) if program_path::folder_marked(path) => {
            return Err(look(path).err().unwrap_or(FileError::Link));
        }
        opened => opened?,
    };
    let meta = file.metadata().map_err(file_error)?;
    crate::require_folder_if_marked::require_folder_if_marked(path, meta.is_dir())?;
    if !meta.is_file() {
        return Err(FileError::NotAFile);
    }
    Ok(file)
}
