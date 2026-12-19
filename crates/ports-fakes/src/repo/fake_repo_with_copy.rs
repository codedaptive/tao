use super::{fake_repo_working_copy::WorkingCopy, FakeRepo};
use ports::{NestedPin, Oid, TrackedEntry};
use std::path::PathBuf;

impl FakeRepo {
    pub fn with_copy(
        mut self,
        top: PathBuf,
        head: Oid,
        tracked: Vec<TrackedEntry>,
        untracked: Vec<PathBuf>,
        ignored: Vec<String>,
        pins: Vec<NestedPin>,
    ) -> Self {
        self.copies.get_mut().insert(top, WorkingCopy {
            head, tracked, untracked, ignored, pins, changes: Vec::new(), lines: Default::default(),
        });
        self
    }
}
