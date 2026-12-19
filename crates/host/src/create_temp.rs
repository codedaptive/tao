use crate::file_error::file_error;
use crate::temp_entry::TempEntry;
use crate::temp_name::temp_name;
use ports::FileError;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn create_temp(
    stem: &str,
    ext: Option<&str>,
    entry: &impl TempEntry,
) -> Result<PathBuf, FileError> {
    let dir = std::env::temp_dir();
    loop {
        let n = NEXT.fetch_add(1, Ordering::Relaxed);
        let path = dir.join(temp_name(stem, std::process::id(), n, ext)?);
        match entry.create(&path) {
            Ok(()) => return Ok(path),
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
            Err(error) => return Err(file_error(error)),
        }
    }
}
