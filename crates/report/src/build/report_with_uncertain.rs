use crate::{Report, Uncertain};

impl Report {
    pub fn with_uncertain(mut self, entries: Vec<Uncertain>) -> Report {
        self.uncertain.extend(entries);
        self.uncertain.sort_by(|a, b| (a.path.as_str(), &a.rule).cmp(&(b.path.as_str(), &b.rule)));
        self.counts.uncertain = self.uncertain.len();
        self
    }
}
