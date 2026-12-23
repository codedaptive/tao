use super::FakeRepo;
use ports::{AddedLines, Oid};
use std::path::Path;

impl FakeRepo {
    pub fn with_added_lines(mut self, top: &Path, base: Oid, lines: Vec<AddedLines>) -> Self {
        self.copy_mut(top).lines.insert(base, lines);
        self
    }
}
