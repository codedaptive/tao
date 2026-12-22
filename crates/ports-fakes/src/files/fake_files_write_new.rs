use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, Files};
use std::path::{Component, Path, PathBuf};

impl FakeFiles {
    pub(super) fn write_new_in(&self, dir: &Path, name: &str, bytes: &[u8]) -> Result<PathBuf, FileError> {
        let mut parts = Path::new(name).components();
        let (Some(Component::Normal(file)), None) = (parts.next(), parts.next()) else {
            return Err(FileError::Outside);
        };
        let resolved = self.resolve_dir(dir)?;
        if self.folder_unreadable(&resolved) {
            return Err(Self::permission_denied());
        }
        self.insert_new(resolved.join(file), ScenarioEntry::File(bytes.to_vec()))?;
        Ok(dir.join(name))
    }
}
