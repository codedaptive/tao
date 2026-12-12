use super::mypy_config;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn mypy_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    rule.config
        .as_ref()
        .map(|config| at.folder.join(config))
        .or_else(|| mypy_config(at.folder, at.top, at.read))
        .into_iter()
        .filter(|path| (at.read)(path).is_some())
        .collect()
}
