use super::hadolint_config;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn hadolint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let exists = |path: &Path| (at.read)(path).is_some();
    hadolint_config(at.folder, rule.config.as_deref(), &exists)
        .filter(|path| exists(path))
        .into_iter()
        .collect()
}
