use ports::{FileError, Files};
use std::path::PathBuf;

pub(crate) struct ScratchDir<'a> {
    pub(crate) path: PathBuf,
    pub(super) files: &'a dyn Files,
}

impl<'a> ScratchDir<'a> {
    pub(crate) fn new(files: &'a dyn Files) -> Result<ScratchDir<'a>, FileError> {
        Ok(ScratchDir { path: files.make_temp_dir("periphery")?, files })
    }
}
