use ports::FileError;
use std::path::Path;

pub(crate) fn require_folder_if_marked(path: &Path, is_dir: bool) -> Result<(), FileError> {
    if program_path::folder_marked(path) && !is_dir {
        return Err(FileError::NotAFolder);
    }
    Ok(())
}
