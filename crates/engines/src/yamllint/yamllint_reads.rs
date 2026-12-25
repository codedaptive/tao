use super::yamllint_config;
use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn yamllint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    held_reads(yamllint_config(rule.config.as_deref(), at.folder, at.top, &|path| config_there(path, at.fs)), at.fs)
}
