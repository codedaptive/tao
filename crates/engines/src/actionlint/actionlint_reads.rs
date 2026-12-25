use super::actionlint_config;
use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn actionlint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    held_reads(actionlint_config(rule.config.as_deref(), at.folder, at.top, &|path| config_there(path, at.fs)), at.fs)
}
