use super::fake_files_root::ROOT;
use super::FakeFiles;
use ports::FileError;
use std::path::{Path, PathBuf};

impl FakeFiles {
    pub(super) fn walk(&self, path: &Path, follow: bool) -> Result<PathBuf, FileError> {
        self.resolve(&Path::new(ROOT).join(path), follow, 40)
    }
}
