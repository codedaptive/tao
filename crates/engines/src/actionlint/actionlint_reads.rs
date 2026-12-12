use super::actionlint_config;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn actionlint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let exists = |path: &Path| (at.read)(path).is_some();
    actionlint_config(rule.config.as_deref(), at.folder, at.top, &exists)
        .filter(|path| exists(path))
        .into_iter()
        .collect()
}
