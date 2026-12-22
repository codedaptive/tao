use crate::file_error::file_error;
use crate::open_in_folder::open_in_folder;
use crate::unmarked::unmarked;
use crate::Disk;
use ports::{FileError, Files};
use std::io::Read;
use std::path::Path;

pub(crate) fn read_no_follow_in(folder: &Path, path: &Path) -> Result<Vec<u8>, FileError> {
    let marked = program_path::folder_marked(path);
    let mut file = match open_in_folder(folder, &unmarked(path)) {
        Err(FileError::Link) if marked => return Err(Disk.read_info(path).err().unwrap_or(FileError::Link)),
        opened => opened?,
    };
    let meta = file.metadata().map_err(file_error)?;
    if marked && !meta.is_dir() {
        return Err(FileError::NotAFolder);
    }
    if !meta.is_file() {
        return Err(FileError::NotAFile);
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(file_error)?;
    Ok(bytes)
}
