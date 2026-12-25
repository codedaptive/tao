//! The ruff settings layer: the settings file ruff uses for a folder (`ruff_settings_file`), the one each ruff rule
//! runs with (`rule_settings_file`) and those a check passes (`ruff_settings_passed`), and what Tao reads from a
//! settings file and the files it extends (`ProjectSettings`), the silencers on each side (`Silencer`,
//! `SilencerSource`, `tao_silencers`) and the one argument that applies them (`silencer_args`), and the copy of the
//! project's settings with its silencers removed that Tao's side runs on (`stripped_text`, `StrippedCopy`). The merge
//! of one check's ruff rules with those settings (`RuffMerge`, `ruff_merge_of`) and each ruff rule's command under it
//! (`merged_cmd`). Whether ruff accepts a settings file (`ruff_settings_verdict`, `ruff_settings_verdict_with`,
//! `SettingsVerdict`). The findings of a ruff rule whose check run completed (`completed_findings`). What the
//! silencers of either side took out of a check (`SettingsSilenced`, `silenced_by_settings`,
//! `silenced_by_settings_with`, one run per settings file in `group_silenced`, through `silenced_cmd`, `missing_of`,
//! `glob_paths` (a Tao glob moved to the run's folder by `rebased_silencer`) and `silenced_of`), and the
//! settings files under the folder no run reads (`settings_not_read`).

mod completed_findings;
mod glob_paths;
mod group_silenced;
mod merged_cmd;
mod missing_of;
mod project_settings;
mod project_settings_of;
mod rebased_silencer;
mod rebased_tao;
mod ruff_merge;
mod ruff_merge_of;
mod ruff_run_completed;
mod ruff_settings_file;
mod ruff_settings_file_in;
mod ruff_settings_passed;
mod ruff_settings_verdict;
mod ruff_settings_verdict_with;
mod rule_settings_file;
mod settings_not_read;
mod settings_silenced;
mod settings_unread;
mod settings_verdict;
mod silenced_by_settings;
mod silenced_by_settings_with;
mod silenced_cmd;
mod silenced_hit;
mod silenced_of;
mod silencer;
mod silencer_args;
mod silencer_source;
mod silencer_source_name;
mod stripped_copy;
mod stripped_copy_drop;
mod stripped_copy_write;
mod stripped_text;
mod tao_silencers;
mod toml_quoted;

#[cfg(test)]
mod completed_findings_tests;
#[cfg(test)]
mod glob_paths_tests;
#[cfg(test)]
mod group_silenced_tests;
#[cfg(test)]
mod merged_cmd_tests;
#[cfg(test)]
mod missing_of_tests;
#[cfg(test)]
mod project_settings_of_tests;
#[cfg(test)]
mod rebased_silencer_tests;
#[cfg(test)]
mod rebased_tao_tests;
#[cfg(test)]
mod ruff_run_completed_tests;
#[cfg(test)]
mod ruff_settings_file_in_tests;
#[cfg(test)]
mod ruff_settings_verdict_with_tests;
#[cfg(test)]
mod rule_settings_file_tests;
#[cfg(test)]
mod settings_not_read_tests;
#[cfg(test)]
mod settings_unread_tests;
#[cfg(test)]
mod silenced_by_settings_with_tests;
#[cfg(test)]
mod silenced_cmd_tests;
#[cfg(test)]
mod silenced_of_tests;
#[cfg(test)]
mod silencer_args_tests;
#[cfg(test)]
mod silencer_source_name_tests;
#[cfg(test)]
mod stripped_copy_drop_tests;
#[cfg(test)]
mod stripped_copy_write_tests;
#[cfg(test)]
mod stripped_text_tests;
#[cfg(test)]
mod tao_silencers_tests;
#[cfg(test)]
mod toml_quoted_tests;

pub(crate) use completed_findings::completed_findings;
pub(crate) use glob_paths::glob_paths;
use group_silenced::group_silenced;
pub(crate) use merged_cmd::merged_cmd;
pub(crate) use missing_of::missing_of;
pub(crate) use project_settings::ProjectSettings;
pub(crate) use project_settings_of::project_settings_of;
pub(crate) use rebased_silencer::rebased_silencer;
pub(crate) use rebased_tao::rebased_tao;
pub(crate) use ruff_merge::RuffMerge;
pub(crate) use ruff_merge_of::ruff_merge_of;
pub use ruff_run_completed::ruff_run_completed;
pub use ruff_settings_file::ruff_settings_file;
pub(crate) use ruff_settings_file_in::ruff_settings_file_in;
pub use ruff_settings_passed::ruff_settings_passed;
pub use ruff_settings_verdict::ruff_settings_verdict;
pub(crate) use ruff_settings_verdict_with::ruff_settings_verdict_with;
pub(crate) use rule_settings_file::rule_settings_file;
pub use settings_not_read::settings_not_read;
pub use settings_silenced::SettingsSilenced;
pub(crate) use settings_unread::settings_unread;
pub use settings_verdict::SettingsVerdict;
pub use silenced_by_settings::silenced_by_settings;
pub(crate) use silenced_by_settings_with::silenced_by_settings_with;
pub(crate) use silenced_cmd::silenced_cmd;
pub(crate) use silenced_hit::SilencedHit;
pub(crate) use silenced_of::silenced_of;
pub(crate) use silencer::Silencer;
pub(crate) use silencer_args::silencer_args;
pub use silencer_source::SilencerSource;
pub(crate) use stripped_copy::StrippedCopy;
pub(crate) use stripped_text::stripped_text;
pub(crate) use tao_silencers::tao_silencers;
pub(crate) use toml_quoted::toml_quoted;
