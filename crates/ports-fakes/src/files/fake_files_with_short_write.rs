use super::{FakeFiles, FilesOp};

impl FakeFiles {
    pub fn with_short_write(mut self, op: FilesOp, n: u64, k: usize) -> Self {
        assert!(matches!(op, FilesOp::WriteNewFile | FilesOp::MakeTempFile | FilesOp::CopyFile));
        self.short_writes.push((op, n, k));
        self
    }
}
