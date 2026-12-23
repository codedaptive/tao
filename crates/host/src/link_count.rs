use std::fs::File;
use std::os::unix::fs::MetadataExt;

pub(crate) fn link_count(file: &File) -> std::io::Result<u64> {
    Ok(file.metadata()?.nlink())
}
