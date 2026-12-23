use super::fake_files_root::ROOT;
use super::FakeFiles;
use std::path::{Path, PathBuf};

impl FakeFiles {
    pub(super) fn unreadable_above(&self, path: &Path) -> Option<PathBuf> {
        let root = Path::new(ROOT);
        path.ancestors().skip(1).filter(|dir| self.unreadable.contains(&root.join(dir))).last().map(Path::to_owned)
    }
}
