use crate::checked_path::checked_path;
use crate::file_error::file_error;
use crate::open_entry_itself::open_entry_itself;
use crate::opened::Opened;
use ports::FileError;
use std::fs::File;
use std::path::Path;

pub(crate) fn open_in_folder(folder: &Path, path: &Path) -> Result<File, FileError> {
    let (mut current, names) = checked_path(folder, path)?;
    let mut handles = Vec::new();
    for name in names {
        let folder_error = |err| match file_error(err) {
            FileError::Other(_) => FileError::FolderUnreadable(current.clone()),
            error => error,
        };
        let Opened::Entry { read, held } = open_entry_itself(&current).map_err(folder_error)? else {
            return Err(FileError::Link);
        };
        if !read.metadata().map_err(folder_error)?.is_dir() {
            return Err(FileError::Link);
        }
        handles.extend(held);
        handles.push(read);
        current.push(name);
    }
    match open_entry_itself(&current).map_err(file_error)? {
        Opened::Link => Err(FileError::Link),
        Opened::Entry { read, .. } => Ok(read),
    }
}
