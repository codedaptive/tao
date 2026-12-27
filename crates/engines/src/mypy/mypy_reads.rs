use super::mypy_config;
use crate::held_or_why::held_or_why;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn mypy_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let config = match &rule.config {
        Some(config) => Some(crate::joined_unless_rooted::joined_unless_rooted(at.folder, config)),
        None => mypy_config(at.folder, at.top, &|path| held_or_why(path, at.fs))?,
    };
    held_reads(config, at.fs)
}
