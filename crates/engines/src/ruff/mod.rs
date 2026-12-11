//! The ruff adapter: the ruff entry (its `ruff check` command, the checks it refuses, ruff's unknown-selector words),
//! the reader of its JSON output, the files it checks when it walks a folder (`is_ruff_file`), and the folders it is
//! given for a narrowed check (`ruff_folders`). The ruff settings layer: the settings file ruff uses for a folder
//! (`ruff_settings_file`), the one each ruff rule runs with (`rule_settings_file`) and those a check passes
//! (`ruff_settings_passed`), and what Tao reads from a settings file and the files it extends (`ProjectSettings`), the
//! silencers on each side (`Silencer`, `SilencerSource`, `tao_silencers`) and the one argument that applies them
//! (`silencer_args`), and the copy of the project's settings with its silencers removed that Tao's side runs on
//! (`stripped_text`, `StrippedCopy`). The merge of one check's ruff rules with those settings (`RuffMerge`,
//! `ruff_merge_of`) and each ruff rule's run under it (`merged_cmd`, `ruff_targets`, `run_ruff_merged`), with the rule
//! the project's own selectors report under (`RUFF_PROJECT`, `ruff_project_rule`, `ruff_project_fixed`). What the
//! silencers of either side took out of a check (`SettingsSilenced`, `silenced_by_settings`, through `silenced_cmd`,
//! `missing_of`, `glob_paths` (a Tao glob moved to the run's folder by `rebased_silencer`) and `silenced_of`, a stopped
//! run's reason read by `stop_text`), and the settings files under the folder no run reads (`settings_not_read`).

mod coded_hits;
mod glob_paths;
mod is_ruff_file;
mod merged_cmd;
mod missing_of;
mod parse_ruff;
mod project_settings;
mod project_settings_of;
mod rebased_silencer;
mod ruff_entry;
mod ruff_folders;
mod ruff_merge;
mod ruff_merge_of;
mod ruff_project;
mod ruff_project_fixed;
mod ruff_project_rule;
mod ruff_refusal;
mod ruff_selects;
mod ruff_settings_file;
mod ruff_settings_file_in;
mod ruff_settings_passed;
mod ruff_settings_verdict;
mod ruff_table;
mod ruff_targets;
mod rule_settings_file;
mod run_ruff_merged;
mod settings_not_read;
mod settings_silenced;
mod settings_verdict;
mod silenced_by_settings;
mod silenced_cmd;
mod silenced_hit;
mod silenced_of;
mod silencer;
mod silencer_args;
mod silencer_source;
mod silencer_source_name;
mod stop_text;
mod stripped_copy;
mod stripped_copy_drop;
mod stripped_copy_write;
mod stripped_text;
mod tao_silencers;
mod toml_quoted;
mod unknown_selector;

#[cfg(test)]
mod integration;
#[cfg(test)]
mod coded_hits_tests;
#[cfg(test)]
mod is_ruff_file_tests;
#[cfg(test)]
mod merged_cmd_tests;
#[cfg(test)]
mod missing_of_tests;
#[cfg(test)]
mod parse_ruff_tests;
#[cfg(test)]
mod project_settings_of_tests;
#[cfg(test)]
mod rebased_silencer_tests;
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
mod ruff_settings_file_in_tests;
#[cfg(test)]
mod ruff_settings_verdict_tests;
#[cfg(test)]
mod ruff_table_tests;
#[cfg(test)]
mod ruff_targets_tests;
#[cfg(test)]
mod rule_settings_file_tests;
#[cfg(test)]
mod run_ruff_merged_tests;
#[cfg(test)]
mod silenced_cmd_tests;
#[cfg(test)]
mod silenced_of_tests;
#[cfg(test)]
mod silencer_args_tests;
#[cfg(test)]
mod silencer_source_name_tests;
#[cfg(test)]
mod stop_text_tests;
#[cfg(test)]
mod stripped_text_tests;
#[cfg(test)]
mod tao_silencers_tests;
#[cfg(test)]
mod toml_quoted_tests;
#[cfg(test)]
mod unknown_selector_tests;

pub(crate) use coded_hits::coded_hits;
pub(crate) use glob_paths::glob_paths;
pub(crate) use is_ruff_file::is_ruff_file;
pub(crate) use merged_cmd::merged_cmd;
pub(crate) use missing_of::missing_of;
pub use parse_ruff::parse_ruff;
pub(crate) use project_settings::ProjectSettings;
pub(crate) use project_settings_of::project_settings_of;
pub(crate) use rebased_silencer::rebased_silencer;
pub use ruff_entry::RUFF;
pub(crate) use ruff_folders::ruff_folders;
pub(crate) use ruff_merge::RuffMerge;
pub(crate) use ruff_merge_of::ruff_merge_of;
pub use ruff_project::RUFF_PROJECT;
pub(crate) use ruff_project_fixed::ruff_project_fixed;
pub use ruff_project_rule::ruff_project_rule;
pub(crate) use ruff_refusal::ruff_refusal;
pub(crate) use ruff_selects::ruff_selects;
pub use ruff_settings_file::ruff_settings_file;
pub(crate) use ruff_settings_file_in::ruff_settings_file_in;
pub use ruff_settings_passed::ruff_settings_passed;
pub use ruff_settings_verdict::ruff_settings_verdict;
#[cfg(test)]
pub(crate) use ruff_settings_verdict::ruff_settings_verdict_with;
pub(crate) use ruff_table::ruff_table;
pub(crate) use ruff_targets::ruff_targets;
pub(crate) use rule_settings_file::rule_settings_file;
pub(crate) use run_ruff_merged::run_ruff_merged;
pub use settings_not_read::settings_not_read;
pub use settings_silenced::SettingsSilenced;
pub use settings_verdict::SettingsVerdict;
pub use silenced_by_settings::silenced_by_settings;
#[cfg(test)]
pub(crate) use silenced_by_settings::silenced_by_settings_with;
pub(crate) use silenced_cmd::silenced_cmd;
pub(crate) use silenced_hit::SilencedHit;
pub(crate) use silenced_of::silenced_of;
pub(crate) use silencer::Silencer;
pub(crate) use silencer_args::silencer_args;
pub use silencer_source::SilencerSource;
pub(crate) use stop_text::stop_text;
pub(crate) use stripped_copy::StrippedCopy;
pub(crate) use stripped_text::stripped_text;
pub(crate) use tao_silencers::tao_silencers;
pub(crate) use toml_quoted::toml_quoted;
pub(crate) use unknown_selector::unknown_selector;
