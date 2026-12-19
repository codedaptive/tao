use super::RepoScenario;
use std::path::PathBuf;

impl RepoScenario {
    pub(super) fn untracked_paths(&self) -> Vec<PathBuf> {
        self.untracked.iter().map(|(path, _)| PathBuf::from(path)).collect()
    }
}
