use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, FileKind, Files};
use std::path::Path;

impl FakeFiles {
    pub(super) fn link(&self, target: &Path, link: &Path) -> Result<(), FileError> {
        if !target.is_absolute() {
            return Err(FileError::Outside);
        }
        let info = self.read_info(target)?;
        self.refuse_marked_new(link)?;
        let text = target.to_str().ok_or(FileError::NotText)?;
        if cfg!(windows) && info.kind == FileKind::File {
            return self.make(link, ScenarioEntry::File(self.read_bytes(target)?));
        }
        self.make(link, ScenarioEntry::Link(text.into()))
    }
}
