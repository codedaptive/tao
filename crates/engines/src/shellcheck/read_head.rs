use ports::Files;
use std::path::Path;

const HEAD_BYTES: u64 = 257;

pub(crate) fn read_head(path: &Path, files: &dyn Files) -> Option<Vec<u8>> {
    files.read_head(path, HEAD_BYTES)
}
