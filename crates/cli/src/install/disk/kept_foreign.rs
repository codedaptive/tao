use crate::file_error_io::file_error_io;
use crate::RecordEntry;
use std::io::{self, Write};
use std::path::Path;

pub(crate) fn kept_foreign(
    files: &dyn ports::Files,
    path: &Path,
    placed: &[RecordEntry],
    out: &mut dyn Write,
) -> io::Result<bool> {
    match files.read_link_info(path) {
        Err(ports::FileError::NotFound) => Ok(false),
        Err(e) => Err(file_error_io(path, &e)),
        Ok(_) if placed.contains(&RecordEntry::File(path.to_path_buf())) => Ok(false),
        Ok(_) => {
            let _ = writeln!(
                out,
                "kept {}: it was not placed by cctao install; move it away and run cctao install again",
                path.display()
            );
            Ok(true)
        }
    }
}
