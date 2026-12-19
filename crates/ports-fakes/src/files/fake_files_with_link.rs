use super::{FakeFiles, ScenarioEntry};
use std::path::Path;

impl FakeFiles {
    pub fn with_link(self, path: impl AsRef<Path>, target: impl Into<String>) -> Self {
        self.insert(path.as_ref(), ScenarioEntry::Link(target.into()))
    }
}
