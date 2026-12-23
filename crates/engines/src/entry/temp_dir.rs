use ports::Files;
use std::path::PathBuf;

pub struct TempDir<'a> {
    pub path: PathBuf,
    pub(super) files: &'a dyn Files,
}
