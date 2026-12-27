use super::fake_files_root::ROOT;
use super::FakeFiles;
use std::path::Path;

impl FakeFiles {
    pub fn with_reparse_point(mut self, path: impl AsRef<Path>) -> Self {
        self.reparse_points
            .get_mut()
            .insert(Path::new(ROOT).join(path.as_ref()));
        self
    }
}
