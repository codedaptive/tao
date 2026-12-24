use crate::file_error::file_error;
use ports::FileError;
use std::io::Write;

pub(crate) fn write_through(writer: &mut impl Write, bytes: &[u8]) -> Result<(), FileError> {
    writer.write_all(bytes).map_err(file_error)
}
