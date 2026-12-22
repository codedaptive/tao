use super::FakeRepo;
use std::path::PathBuf;

impl FakeRepo {
    pub fn with_file(mut self, path: PathBuf) -> Self {
        self.files.insert(path);
        self
    }
}
