use ports::Files;
use std::path::PathBuf;

pub(crate) struct StrippedCopy<'a> {
    pub(crate) path: PathBuf,
    pub(super) folder: PathBuf,
    pub(super) files: &'a dyn Files,
}
