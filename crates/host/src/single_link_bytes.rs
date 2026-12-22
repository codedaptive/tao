use crate::link_count::link_count;
use crate::read_if_single_link::read_if_single_link;
use ports::FileError;
use std::fs::File;

pub(crate) fn single_link_bytes(mut file: File) -> Result<Vec<u8>, FileError> {
    read_if_single_link(&mut file, link_count)
}
