//! `RuffMerge`: what one check knows of the ruff settings its ruff rules run with.

use super::{ProjectSettings, Silencer, StrippedCopy};
use rules::SettingsWin;
use std::path::PathBuf;

/// The merge of one check's ruff rules with the project's ruff settings (SPEC-engine-settings 1), read once per check
/// by `ruff_merge_of` and read by `merged_cmd` for each ruff rule's run. Dropping it removes its stripped copies.
pub(crate) struct RuffMerge {
    /// The rule file's preference: whose silencers win over the other side's selection.
    pub(crate) settings_win: SettingsWin,
    /// Tao's silencers, from every ruff rule of the rule file; they apply to every ruff rule's run.
    pub(crate) tao: Vec<Silencer>,
    /// T: the checks of the rule file's ruff rules other than `ruff-project`.
    pub(crate) tao_checks: Vec<String>,
    /// The project settings file ruff uses for the rule file's folder, if any.
    pub(crate) found: Option<PathBuf>,
    /// Each settings file a ruff rule runs with (its config, else `found`), with what reading it gave.
    pub(crate) settings: Vec<(PathBuf, Result<ProjectSettings, String>)>,
    /// Each stripped copy made (settings_win tao only, for a settings file with a silencer), or why it could not be.
    pub(crate) stripped: Vec<(PathBuf, Result<StrippedCopy, String>)>,
}
