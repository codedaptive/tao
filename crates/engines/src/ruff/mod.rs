mod ruff_reads;
mod across_drives;
mod coded_hits;
mod is_ruff_file;
mod parse_ruff;
mod path_from;
mod ruff_entry;
mod ruff_folders;
mod ruff_project;
mod ruff_project_fixed;
mod ruff_project_rule;
mod ruff_project_rule_read;
mod ruff_refusal;
mod ruff_selects;
mod ruff_table;
mod ruff_targets;
mod ruff_answered;
mod ruff_unmerged;
mod run_ruff_merged;
mod settings;
mod stop_text;
mod unknown_selector;

#[cfg(test)]
mod ruff_reads_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod across_drives_tests;
#[cfg(test)]
mod coded_hits_tests;
#[cfg(test)]
mod is_ruff_file_tests;
#[cfg(test)]
mod parse_ruff_tests;
#[cfg(test)]
mod path_from_tests;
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
mod ruff_answered_tests;
#[cfg(test)]
mod ruff_unmerged_tests;
#[cfg(test)]
mod run_ruff_merged_tests;
#[cfg(test)]
mod stop_text_tests;
#[cfg(test)]
mod unknown_selector_tests;

pub(crate) use ruff_reads::ruff_reads;
pub(crate) use across_drives::across_drives;
pub(crate) use coded_hits::coded_hits;
pub(crate) use is_ruff_file::is_ruff_file;
pub use parse_ruff::parse_ruff;
pub(crate) use path_from::path_from;
pub use ruff_entry::RUFF;
pub(crate) use ruff_folders::ruff_folders;
pub use ruff_project::RUFF_PROJECT;
pub(crate) use ruff_project_fixed::ruff_project_fixed;
pub use ruff_project_rule::ruff_project_rule;
pub use ruff_project_rule_read::ruff_project_rule_read;
pub(crate) use ruff_refusal::ruff_refusal;
pub(crate) use ruff_selects::ruff_selects;
pub(crate) use ruff_table::ruff_table;
pub(crate) use ruff_targets::ruff_targets;
pub(crate) use ruff_answered::ruff_answered;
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
