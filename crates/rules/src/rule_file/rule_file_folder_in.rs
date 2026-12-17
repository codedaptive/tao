use super::RuleFile;
use std::path::{Path, PathBuf};

impl RuleFile {
    pub fn folder_in(&self, base: &Path) -> PathBuf {
        base.join(&self.folder)
    }
}
