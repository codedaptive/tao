use super::hadolint_config;
use crate::config_there::config_there;
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn hadolint_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    held_reads(hadolint_config(at.folder, rule.config.as_deref(), &|path| config_there(path, at.fs)), at.fs)
}
