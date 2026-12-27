use crate::file_error::file_error;
use ports::FileError;
use std::io::{self, Read};

pub(crate) fn read_if_linked<R: Read>(
    reader: &mut R,
    count: impl Fn(&R) -> io::Result<u64>,
    refuse_hard_links: bool,
) -> Result<Vec<u8>, FileError> {
    require_linked(count(reader), refuse_hard_links)?;
    let mut bytes = Vec::new();
    reader.read_to_end(&mut bytes).map_err(file_error)?;
    require_linked(count(reader), refuse_hard_links)?;
    Ok(bytes)
}

fn require_linked(count: io::Result<u64>, refuse_hard_links: bool) -> Result<(), FileError> {
    match count.map_err(file_error)? {
        0 => Err(FileError::Changed),
        2.. if refuse_hard_links => Err(FileError::HardLinked),
        _ => Ok(()),
    }
}
