//! The project's ruff settings split into selectors, silencers and the rest, and the rule-file text an import writes.

mod append_block;
mod apply_gain;
mod find_table;
mod glob_table_text;
mod import_rule_text;
mod import_rules;
mod key_line;
mod key_line_type;
mod list_text;
mod new_rule_lines;
mod new_ruff_rule;
mod next_header;
mod params_lines;
mod plan_import_rules;
mod push_new;
mod rebase_kept_paths;
mod put_config;
mod put_param;
mod ruff_settings_parts;
mod rule_file_edit;
mod rule_gain;
mod split_ruff_settings;
mod string_list;
mod toml_string;

pub(crate) use import_rule_text::import_rule_text;
pub(crate) use import_rules::ImportRules;
#[cfg(test)]
pub(crate) use new_ruff_rule::NewRuffRule;
pub(crate) use plan_import_rules::plan_import_rules;
pub(crate) use rebase_kept_paths::rebase_kept_paths;
pub(crate) use rule_file_edit::RuleFileEdit;
#[cfg(test)]
pub(crate) use rule_gain::RuleGain;
pub(crate) use split_ruff_settings::split_ruff_settings;

#[cfg(test)]
mod import_rule_text_tests;
#[cfg(test)]
mod plan_import_rules_tests;
#[cfg(test)]
mod rebase_kept_paths_tests;
#[cfg(test)]
mod split_ruff_settings_tests;
