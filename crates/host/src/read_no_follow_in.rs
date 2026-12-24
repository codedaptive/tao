use crate::file_error::file_error;
use crate::open_no_follow::open_no_follow;
use ports::{FileError, FileInfo};
use std::io::Read;
use std::path::Path;

pub(crate) fn read_no_follow_in(
    folder: &Path,
    path: &Path,
    look: impl Fn(&Path) -> Result<FileInfo, FileError>,
) -> Result<Vec<u8>, FileError> {
    let mut file = open_no_follow(folder, path, look)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(file_error)?;
    Ok(bytes)
}
