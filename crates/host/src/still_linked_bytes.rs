use crate::link_count::link_count;
use crate::read_if_linked::read_if_linked;
use ports::FileError;
use std::fs::File;

pub(crate) fn still_linked_bytes(mut file: File) -> Result<Vec<u8>, FileError> {
    read_if_linked(&mut file, link_count, false)
}
