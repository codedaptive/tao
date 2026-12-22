use program_path::folder_marked;
use super::fake_files_root::ROOT;
use super::{FakeFiles, ScenarioEntry};
use ports::FileError;
use std::path::{Path, PathBuf};

impl FakeFiles {
    pub(super) fn walk(&self, path: &Path, follow: bool) -> Result<PathBuf, FileError> {
        if self.unreadable_above(path).is_some() {
            return Err(FileError::Other("permission denied".into()));
        }
        let resolved = self.resolve(&Path::new(ROOT).join(path), follow, 40)?;
        if self.unreadable_above(&resolved).is_some() {
            return Err(FileError::Other("permission denied".into()));
        }
        if follow && folder_marked(path) && !matches!(self.tree.borrow().get(&resolved), Some(ScenarioEntry::Folder)) {
            return Err(FileError::NotAFolder);
        }
        Ok(resolved)
    }
}
