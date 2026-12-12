use super::repo_config;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn phpstan_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let exists = |path: &Path| (at.read)(path).is_some();
    repo_config(rule.config.as_deref(), at.folder, &exists)
        .filter(|path| exists(path))
        .into_iter()
        .collect()
}
