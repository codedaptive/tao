use ports::Files;
use std::path::PathBuf;

pub struct TempFile<'a> {
    pub path: PathBuf,
    pub(super) files: &'a dyn Files,
}
