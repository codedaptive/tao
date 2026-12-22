use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn link(&self, target: &Path, link: &Path) -> Result<(), FileError> {
        if !target.is_absolute() {
            return Err(FileError::Outside);
        }
        self.read_info(target)?;
        let target = target.to_str().ok_or(FileError::NotText)?;
        self.make(link, ScenarioEntry::Link(target.into()))
    }
}
