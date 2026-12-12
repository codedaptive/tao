//! `silenced_by_settings`: what the ruff settings of either side silenced in one check. It reads the settings and
//! writes stripped copies on the disk, so its test is ruff/integration/silenced_by_settings_tests.rs.

use super::{silenced_by_settings_with, SettingsSilenced};
use crate::check_host::check_host;
use crate::types::CheckedRules;
use rules::{RelPath, RuleFile};
use std::cell::Cell;
use std::path::Path;

/// What the settings silenced in the check whose runs are `checked`, run through the production host; `Err` with the
/// reason when a count cannot be trusted (`silenced_by_settings_with`).
pub fn silenced_by_settings(
    file: &RuleFile,
    rule_file: &Path,
    repo: &Path,
    only: &[RelPath],
    checked: &CheckedRules,
) -> Result<Vec<SettingsSilenced>, String> {
    silenced_by_settings_with(file, rule_file, repo, only, checked, &check_host(None, &Cell::new(None), &Default::default()))
}
