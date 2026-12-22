use crate::file_error::file_error;
use crate::link_count::link_count;
use ports::FileError;
use std::fs::File;
use std::io::Read;

pub(crate) fn single_link_bytes(mut file: File) -> Result<Vec<u8>, FileError> {
    require_single_link(&file)?;
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(file_error)?;
    require_single_link(&file)?;
    Ok(bytes)
}

fn require_single_link(file: &File) -> Result<(), FileError> {
    match link_count(file).map_err(file_error)? {
        0 => Err(FileError::Changed),
        1 => Ok(()),
        _ => Err(FileError::HardLinked),
    }
}
