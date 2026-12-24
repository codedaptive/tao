use crate::file_error::file_error;
use crate::unmarked::unmarked;
use ports::{FileError, FileInfo, FileKind};
use std::fs;
use std::path::Path;

pub(crate) fn make_folders(dir: &Path, look: impl Fn(&Path) -> Result<FileInfo, FileError>) -> Result<(), FileError> {
    let itself = unmarked(dir);
    let result = if program_path::dot_marked(dir) {
        match itself.metadata() {
            Ok(meta) if meta.is_dir() => Ok(()),
            Ok(_) => Err(FileError::NotAFolder),
            Err(error) => Err(file_error(error)),
        }
    } else {
        fs::create_dir_all(&itself).map_err(file_error)
    };
    match result {
        Err(FileError::Exists) => Err(FileError::NotAFolder),
        Err(FileError::NotFound)
            if itself
                .ancestors()
                .any(|a| look(a).is_ok_and(|info| info.kind == FileKind::File)) =>
        {
            Err(FileError::NotAFolder)
        }
        result => result,
    }
}
