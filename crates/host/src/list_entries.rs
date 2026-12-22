use crate::file_error::file_error;
use ports::{DirEntry, FileError};
use std::fs;
use std::path::PathBuf;

pub(crate) fn list_entries(dir: PathBuf) -> Result<Vec<DirEntry>, FileError> {
    let mut entries = Vec::new();
    for entry in fs::read_dir(dir).map_err(file_error)? {
        let entry = entry.map_err(file_error)?;
        let kind = crate::file_kind_of::file_kind_of(entry.file_type().map_err(file_error)?);
        entries.push(DirEntry { name: entry.file_name(), kind });
    }
    entries.sort_unstable_by(|a, b| a.name.cmp(&b.name));
    Ok(entries)
}
