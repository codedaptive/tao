use super::{FakeFiles, FilesOp};
use ports::FileError;

impl FakeFiles {
    pub fn with_failing_call(mut self, op: FilesOp, n: u64, error: FileError) -> Self {
        self.failing.push((op, n, error));
        self
    }
}
