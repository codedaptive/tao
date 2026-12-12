//! The ruff adapter: the ruff entry (its `ruff check` command, the checks it refuses, ruff's unknown-selector words),
//! the reader of its JSON output, the files it checks when it walks a folder (`is_ruff_file`), and the folders it is
//! given for a narrowed check (`ruff_folders`). Each ruff rule's run under the merge with the project's settings
//! (`ruff_targets`, `run_ruff_merged`), with the rule the project's own selectors report under (`RUFF_PROJECT`,
//! `ruff_project_rule`, `ruff_project_fixed`), and a stopped run's reason (`stop_text`). The ruff settings layer, from
//! the settings files and their silencers to the merge and what the silencers took out of a check, is `settings`.

mod coded_hits;
mod is_ruff_file;
mod parse_ruff;
mod ruff_entry;
mod ruff_folders;
mod ruff_project;
mod ruff_project_fixed;
mod ruff_project_rule;
mod ruff_refusal;
mod ruff_selects;
mod ruff_table;
mod ruff_targets;
mod ruff_unmerged;
mod run_ruff_merged;
mod settings;
mod stop_text;
mod unknown_selector;

#[cfg(test)]
mod integration;
#[cfg(test)]
mod coded_hits_tests;
#[cfg(test)]
mod is_ruff_file_tests;
#[cfg(test)]
mod parse_ruff_tests;
#[cfg(test)]
mod ruff_entry_tests;
#[cfg(test)]
mod ruff_folders_tests;
#[cfg(test)]
mod ruff_project_fixed_tests;
#[cfg(test)]
mod ruff_refusal_tests;
#[cfg(test)]
mod ruff_selects_tests;
#[cfg(test)]
mod ruff_table_tests;
#[cfg(test)]
mod ruff_targets_tests;
#[cfg(test)]
mod ruff_unmerged_tests;
#[cfg(test)]
mod run_ruff_merged_tests;
#[cfg(test)]
mod stop_text_tests;
#[cfg(test)]
mod unknown_selector_tests;

pub(crate) use coded_hits::coded_hits;
pub(crate) use is_ruff_file::is_ruff_file;
pub use parse_ruff::parse_ruff;
pub use ruff_entry::RUFF;
pub(crate) use ruff_folders::ruff_folders;
pub use ruff_project::RUFF_PROJECT;
pub(crate) use ruff_project_fixed::ruff_project_fixed;
pub use ruff_project_rule::ruff_project_rule;
pub(crate) use ruff_refusal::ruff_refusal;
pub(crate) use ruff_selects::ruff_selects;
pub(crate) use ruff_table::ruff_table;
pub(crate) use ruff_targets::ruff_targets;
pub(crate) use ruff_unmerged::ruff_unmerged;
#[cfg(test)]
pub(crate) use run_ruff_merged_tests::hits_without_settings;
pub(crate) use run_ruff_merged::run_ruff_merged;
pub(crate) use settings::{merged_cmd, project_settings_of, ruff_merge_of, RuffMerge};
pub use settings::{
    ruff_run_completed, ruff_settings_file, ruff_settings_passed, ruff_settings_verdict, settings_not_read,
    silenced_by_settings, SettingsSilenced, SettingsVerdict, SilencerSource,
};
#[cfg(test)]
pub(crate) use settings::{silenced_by_settings_with, ProjectSettings, Silencer, StrippedCopy};
pub(crate) use stop_text::stop_text;
pub(crate) use unknown_selector::unknown_selector;
