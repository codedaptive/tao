use crate::file_error_io::file_error_io;
use ports::{FileError, Files};
use std::io;
use std::path::Path;

pub(crate) fn write_new(files: &dyn Files, file: &Path, text: &str) -> io::Result<()> {
    let dir = file.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = file.file_name().and_then(|s| s.to_str()).ok_or_else(|| file_error_io(file, &FileError::Outside))?;
    files.write_new_file(dir, name, text.as_bytes(), None).map(|_| ()).map_err(|e| file_error_io(file, &e))
}
