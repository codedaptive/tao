use super::yamllint_config;
use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn yamllint_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let exists = |path: &Path| regular_text(path, at.fs).is_some();
    yamllint_config(rule.config.as_deref(), at.folder, at.top, &exists)
        .into_iter()
        .filter(|path| exists(path))
        .collect()
}
