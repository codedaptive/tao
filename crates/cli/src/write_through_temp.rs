use crate::file_error_io::file_error_io;
use ports::{FileError, Files};
use std::io;
use std::path::Path;

pub(crate) fn write_through_temp(files: &dyn Files, dest: &Path, bytes: &[u8], mode: Option<u32>) -> io::Result<()> {
    let dir = dest.parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let name = dest.file_name().unwrap_or_default().to_string_lossy();
    let pid = std::process::id();
    let mut n = 0u64;
    let temp = loop {
        let temp_name = format!(".{name}.{pid}.{n}.installing");
        match files.write_new_file(dir, &temp_name, bytes, mode) {
            Ok(path) => break path,
            Err(FileError::Exists) => n += 1,
            Err(e) => return Err(file_error_io(dest, &e)),
        }
    };
    files.rename(&temp, dest).map_err(|e| {
        let _ = files.remove_temp_file(&temp);
        file_error_io(dest, &e)
    })
}
