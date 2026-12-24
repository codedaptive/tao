use super::{FakeFiles, ScenarioEntry};
use ports::{FileError, Files};
use std::path::{Component, Path, PathBuf};

impl FakeFiles {
    pub(super) fn write_new_in(&self, dir: &Path, name: &str, bytes: &[u8], mode: Option<u32>) -> Result<PathBuf, FileError> {
        let mut parts = Path::new(name).components();
        let (Some(Component::Normal(file)), None) = (parts.next(), parts.next()) else {
            return Err(FileError::Outside);
        };
        let resolved = self.resolve_dir(dir)?;
        if self.folder_unreadable(&resolved) {
            return Err(Self::permission_denied());
        }
        let path = resolved.join(file);
        self.insert_new(path.clone(), ScenarioEntry::File(bytes.to_vec()))?;
        self.write_new_modes.borrow_mut().insert(dir.join(name), mode);
        if let Some(mode) = mode {
            self.modes.borrow_mut().insert(path, mode & 0o777);
        }
        Ok(dir.join(name))
    }
}
