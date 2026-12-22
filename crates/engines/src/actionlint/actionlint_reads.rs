use super::actionlint_config;
use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn actionlint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let exists = |path: &Path| regular_text(path, at.fs).is_some();
    actionlint_config(rule.config.as_deref(), at.folder, at.top, &exists)
        .filter(|path| exists(path))
        .into_iter()
        .collect()
}
