use crate::EnginePorts;
use super::{silenced_by_settings_with, SettingsSilenced};
use crate::check_host::check_host;
use crate::types::CheckedRules;
use rules::{RelPath, RuleFile};
use std::path::Path;

pub fn silenced_by_settings(
    file: &RuleFile,
    rule_file: &Path,
    repo: &Path,
    only: &[RelPath],
    checked: &CheckedRules,
    ports: EnginePorts<'_>,
) -> Result<Vec<SettingsSilenced>, String> {
    check_host(ports, None, |host| silenced_by_settings_with(file, rule_file, repo, only, checked, host))
}
