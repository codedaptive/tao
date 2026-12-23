use super::FakeRepo;
use std::path::PathBuf;

impl FakeRepo {
    pub fn with_folder(mut self, path: PathBuf) -> Self {
        self.folders.insert(path);
        self
    }
}
