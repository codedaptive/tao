use crate::{Report, Skipped};

impl Report {
    pub fn with_skipped(mut self, entries: Vec<Skipped>) -> Report {
        self.counts.skipped = entries.len();
        self.skipped = entries;
        self
    }
}
