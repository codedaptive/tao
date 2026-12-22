use crate::file_error::file_error;
use ports::FileError;
use std::io::{self, Read};

pub(crate) fn read_if_single_link<R: Read>(
    reader: &mut R,
    count: impl Fn(&R) -> io::Result<u64>,
) -> Result<Vec<u8>, FileError> {
    require_single_link(reader, &count)?;
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).map_err(file_error)?;
    require_single_link(reader, &count)?;
    Ok(bytes)
}

fn require_single_link<R>(reader: &R, count: &impl Fn(&R) -> io::Result<u64>) -> Result<(), FileError> {
    match count(reader).map_err(file_error)? {
        0 => Err(FileError::Changed),
        1 => Ok(()),
        _ => Err(FileError::HardLinked),
    }
}
