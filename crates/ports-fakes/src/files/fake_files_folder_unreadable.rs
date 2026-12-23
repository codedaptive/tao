use super::fake_files_root::ROOT;
use super::FakeFiles;
use std::path::Path;

impl FakeFiles {
    pub(super) fn folder_unreadable(&self, path: &Path) -> bool {
        self.unreadable.contains(&Path::new(ROOT).join(path))
    }
}
