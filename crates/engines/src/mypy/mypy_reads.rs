use super::mypy_config;
use crate::reads_at::ReadsAt;
use crate::regular_text::regular_text;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn mypy_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    rule.config
        .as_ref()
        .map(|config| at.folder.join(config))
        .or_else(|| mypy_config(at.folder, at.top, &|path| regular_text(path, at.fs)))
        .into_iter()
        .filter(|path| regular_text(path, at.fs).is_some())
        .collect()
}
