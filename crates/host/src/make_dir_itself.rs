use crate::file_error::file_error;
use crate::unmarked::unmarked;
use ports::{FileError, FileInfo, FileKind};
use std::fs;
use std::path::Path;

pub(crate) fn make_dir_itself(dir: &Path, look: impl Fn(&Path) -> Result<FileInfo, FileError>) -> Result<(), FileError> {
    if program_path::dot_marked(dir) {
        return crate::refuse_marked_new::refuse_marked_new(dir);
    }
    let itself = unmarked(dir);
    match fs::create_dir(&itself).map_err(file_error) {
        Err(FileError::Exists)
            if program_path::folder_marked(dir) && !look(&itself).is_ok_and(|info| info.kind == FileKind::Folder) =>
        {
            Err(FileError::NotAFolder)
        }
        Err(FileError::NotFound)
            if itself
                .parent()
                .is_some_and(|parent| look(parent).is_ok_and(|info| info.kind == FileKind::File)) =>
        {
            Err(FileError::NotAFolder)
        }
        result => result,
    }
}
