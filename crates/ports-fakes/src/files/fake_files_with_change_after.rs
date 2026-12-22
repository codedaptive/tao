use super::fake_files_root::ROOT;
use super::{FakeFiles, FilesOp, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_change_after(
        mut self,
        op: FilesOp,
        n: u64,
        path: impl AsRef<Path>,
        entry: Option<ScenarioEntry>,
    ) -> Self {
        self.changes.push((op, n, Path::new(ROOT).join(path), entry));
        self
    }
}
