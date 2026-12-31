//! The crate's private modules, re-exported to the crate by lib.rs.
//! Over 150 lines (charter, Size limit): this file declares the zone's test modules, which the charter has each folder's
//! mod.rs declare.

pub(crate) mod absent_at_base;
pub(crate) mod absent_in_folder;
pub(crate) mod absent_keep;
pub(crate) mod absent_skipped;
pub(crate) mod answered_chars;
pub(crate) mod arg_units;
pub(crate) mod asked_once;
#[cfg(test)]
mod asked_once_tests;
pub(crate) mod availability_from;
pub(crate) mod availability_in;
pub(crate) mod availability_of;
pub(crate) mod availability_with;
pub(crate) mod base_checked;
pub(crate) mod base_copy_guard;
mod base_copy_guard_new;
pub(crate) mod base_only;
pub(crate) mod beside_top;
pub(crate) mod cannot_turn_off;
pub(crate) mod cargo_config_paths;
pub(crate) mod cargo_inputs;
pub(crate) mod cargo_worker_jobs;
pub(crate) mod change_of;
pub(crate) mod check_batched;
pub(crate) mod check_host;
pub(crate) mod check_run;
pub(crate) mod checked_files;
pub(crate) mod checked_out;
pub(crate) mod code_list;
pub(crate) mod command_line_fits;
pub(crate) mod command_line_units;
pub(crate) mod command_words;
pub(crate) mod compile_database;
pub(crate) mod config_missing;
pub(crate) mod config_there;
pub(crate) mod counted_chars;
pub(crate) mod covers;
pub(crate) mod engine_hits;
pub(crate) mod engine_hits_with;
pub(crate) mod engine_keep;
pub(crate) mod engine_reads;
pub(crate) mod engine_listed;
pub(crate) mod engine_version;
pub(crate) mod engine_versions;
pub(crate) mod entry_of;
pub(crate) mod failed;
pub(crate) mod file_or_noted;
pub(crate) mod files_at;
#[cfg(test)]
mod files_at_tests;
pub(crate) mod files_in_folder;
pub(crate) mod findings_from;
pub(crate) mod fits_or_stop;
pub(crate) mod flow_ready;
pub(crate) mod flowed;
pub(crate) mod folder_files;
pub(crate) mod git_listing;
#[cfg(test)]
mod git_listing_tests;
pub(crate) mod git_stop;
pub(crate) mod listing_failed;
pub(crate) mod group_threshold;
pub(crate) mod groups_of;
pub(crate) mod head_top_forms;
pub(crate) mod held_or_why;
pub(crate) mod held_reads;
pub(crate) mod held_text;
pub(crate) mod host;
pub(crate) mod in_scope;
pub(crate) mod is_binary_span;
pub(crate) mod is_file_at;
pub(crate) mod is_file_not_followed;
pub(crate) mod is_folder_at;
pub(crate) mod is_folder_not_followed;
pub(crate) mod is_regular_file;
pub(crate) mod joined_unless_rooted;
pub(crate) mod kept_by;
pub(crate) mod line_count_of;
pub(crate) mod link_beside_top;
pub(crate) mod link_head_entries;
pub(crate) mod link_into;
pub(crate) mod link_plan;
pub(crate) mod listed_at;
#[cfg(test)]
mod listed_at_tests;
pub(crate) mod listed_in_folder;
pub(crate) mod make_base_copy;
pub(crate) mod moved_args;
pub(crate) mod moved_path;
pub(crate) mod narrow_keep;
pub(crate) mod narrows;
pub(crate) mod no_file_listed;
pub(crate) mod no_file_match;
pub(crate) mod no_file_rules;
pub(crate) mod no_file_rules_listed;
pub(crate) mod no_file_under;
pub(crate) mod no_script;
pub(crate) mod not_available_cause_of;
pub(crate) mod not_on_path_why;
pub(crate) mod null_device;
pub(crate) mod null_device_str;
pub(crate) mod operand;
pub(crate) mod outside;
pub(crate) mod own_copy;
pub(crate) mod package_cut;
pub(crate) mod parse_failed;
pub(crate) mod path_batches;
pub(crate) mod paths_given;
pub(crate) mod pick_at;
pub(crate) mod printed_start;
pub(crate) mod probed_version;
pub(crate) mod proc_error_copy;
pub(crate) mod process_stop;
pub(crate) mod program_for;
pub(crate) mod pylint_ini_jobs;
pub(crate) mod pylint_worker_jobs;
pub(crate) mod ran;
pub(crate) mod read_code_list;
pub(crate) mod reads_at;
pub(crate) mod reads_fn;
pub(crate) mod refuse_unread;
pub(crate) mod refused;
pub(crate) mod rel_to_folder;
pub(crate) mod remove_base_copy;
pub(crate) mod replayed_run;
pub(crate) mod repo_top;
pub(crate) mod repo_top_or_none;
pub(crate) mod resolved_program;
pub(crate) mod resolved_top;
pub(crate) mod rewritten_compile_commands;
pub(crate) mod rewritten_compile_flags;
pub(crate) mod root_holding;
pub(crate) mod rule_availability_in;
pub(crate) mod rule_folder;
pub(crate) mod rule_folder_or_why;
pub(crate) mod rule_host;
pub(crate) mod rule_params;
pub(crate) mod rule_reads;
pub(crate) mod rule_run_of;
pub(crate) mod run_group;
pub(crate) mod run_in_copy;
pub(crate) mod run_pass;
pub(crate) mod run_rules_at_base;
pub(crate) mod run_rules_counted_with;
pub(crate) mod run_rules_listed;
pub(crate) mod run_rules_versioned_at;
pub(crate) mod run_rules_versioned_with;
pub(crate) mod runs_apart;
pub(crate) mod script_paths;
#[cfg(test)]
mod script_paths_tests;
pub(crate) mod sets_dir_threshold;
pub(crate) mod shared_cmd;
pub(crate) mod shared_groups;
pub(crate) mod shares_with;
pub(crate) mod skipped_from;
pub(crate) mod source_files;
pub(crate) mod stop_text;
pub(crate) mod stop_unless_outside_repository;
pub(crate) mod stopped;
pub(crate) mod swift_files;
pub(crate) mod text_line_count;
pub(crate) mod too_long;
pub(crate) mod too_many_lines;
pub(crate) mod top_or_folder;
pub(crate) mod types;
pub(crate) mod unavailable;
pub(crate) mod under_only;
pub(crate) mod unreadable_why;
pub(crate) mod union_args;
mod union_operands;
pub(crate) use union_operands::union_operands;
pub(crate) mod unknown_rule_run;
pub(crate) mod unrun;
pub(crate) mod untracked_range_end;
pub(crate) mod var_names;
pub(crate) mod version_in;
pub(crate) mod version_with;
pub(crate) mod widened_only;
pub(crate) mod windows_path;
pub(crate) mod with_paths;
pub(crate) mod worker_argv;
pub(crate) mod worker_control;
pub(crate) mod worker_count;
pub(crate) mod worker_env;
pub(crate) mod worker_flag;
pub(crate) mod worker_flag_supported;
pub(crate) mod worker_launch;
pub(crate) mod worker_runtime;
pub(crate) mod write_compile_database;
pub(crate) mod yaml;

pub(crate) use arg_units::arg_units;
pub(crate) use check_batched::check_batched;
pub(crate) use command_line_fits::{command_line_fits, COMMAND_LINE_LIMIT};
pub(crate) use command_line_units::command_line_units;
pub(crate) use path_batches::path_batches;

#[cfg(test)]
pub(crate) mod absent_at_base_tests;
#[cfg(test)]
pub(crate) mod absent_in_folder_tests;
#[cfg(test)]
pub(crate) mod absent_keep_tests;
#[cfg(test)]
pub(crate) mod absent_skipped_tests;
#[cfg(test)]
pub(crate) mod answered_chars_tests;
#[cfg(test)]
pub(crate) mod arg_units_tests;
#[cfg(test)]
pub(crate) mod availability_from_tests;
#[cfg(test)]
pub(crate) mod availability_with_tests;
#[cfg(test)]
pub(crate) mod disk_ports;
#[cfg(test)]
pub(crate) mod fake_ports;
#[cfg(test)]
pub(crate) mod base_checked_tests;
#[cfg(test)]
pub(crate) mod base_only_tests;
#[cfg(test)]
pub(crate) mod beside_top_tests;
#[cfg(test)]
pub(crate) mod check_batched_tests;
#[cfg(test)]
pub(crate) mod check_host_tests;
#[cfg(test)]
pub(crate) mod check_run_tests;
#[cfg(test)]
pub(crate) mod checked_files_tests;
#[cfg(test)]
pub(crate) mod checked_out_tests;
#[cfg(test)]
pub(crate) mod command_line_fits_tests;
#[cfg(test)]
pub(crate) mod command_line_units_tests;
#[cfg(test)]
pub(crate) mod command_words_tests;
#[cfg(test)]
pub(crate) mod compile_database_tests;
#[cfg(test)]
pub(crate) mod config_missing_tests;
#[cfg(test)]
pub(crate) mod config_there_tests;
#[cfg(test)]
pub(crate) mod counted_chars_tests;
#[cfg(test)]
pub(crate) mod covers_tests;
#[cfg(test)]
pub(crate) mod engine_hits_tests;
#[cfg(test)]
pub(crate) mod engine_hits_with_tests;
#[cfg(test)]
pub(crate) mod engine_keep_tests;
#[cfg(test)]
pub(crate) mod engine_listed_tests;
#[cfg(test)]
pub(crate) mod engine_reads_tests;
#[cfg(test)]
pub(crate) mod engine_version_tests;
#[cfg(test)]
pub(crate) mod engine_versions_tests;
#[cfg(test)]
pub(crate) mod entry_of_tests;
#[cfg(test)]
pub(crate) mod failed_tests;
#[cfg(test)]
pub(crate) mod file_or_noted_tests;
#[cfg(test)]
pub(crate) mod findings_from_tests;
#[cfg(test)]
pub(crate) mod fits_or_stop_tests;
#[cfg(test)]
pub(crate) mod flow_ready_tests;
#[cfg(test)]
pub(crate) mod flowed_tests;
#[cfg(test)]
pub(crate) mod folder_files_tests;
#[cfg(test)]
pub(crate) mod git_stop_tests;
#[cfg(test)]
pub(crate) mod listing_failed_tests;
#[cfg(test)]
pub(crate) mod run_in_copy_tests;
#[cfg(test)]
pub(crate) mod group_threshold_tests;
#[cfg(test)]
pub(crate) mod groups_of_tests;
#[cfg(test)]
pub(crate) mod head_top_forms_tests;
#[cfg(test)]
pub(crate) mod held_or_why_tests;
#[cfg(test)]
pub(crate) mod held_reads_tests;
#[cfg(test)]
pub(crate) mod held_text_tests;
#[cfg(test)]
pub(crate) mod in_scope_tests;
#[cfg(test)]
pub(crate) mod integration;
#[cfg(test)]
pub(crate) mod is_binary_span_tests;
#[cfg(test)]
pub(crate) mod is_file_at_tests;
#[cfg(test)]
pub(crate) mod is_file_not_followed_tests;
#[cfg(test)]
pub(crate) mod is_folder_at_tests;
#[cfg(test)]
pub(crate) mod is_folder_not_followed_tests;
#[cfg(test)]
pub(crate) mod is_regular_file_tests;
#[cfg(test)]
pub(crate) mod joined_unless_rooted_tests;
#[cfg(test)]
pub(crate) mod kept_by_tests;
#[cfg(test)]
pub(crate) mod line_count_of_tests;
#[cfg(test)]
mod link_beside_top_tests;
#[cfg(test)]
mod link_head_entries_tests;
#[cfg(test)]
mod link_into_tests;
#[cfg(test)]
mod remove_base_copy_tests;
#[cfg(test)]
mod write_compile_database_tests;
#[cfg(test)]
pub(crate) mod link_plan_tests;
#[cfg(test)]
pub(crate) mod make_base_copy_tests;
#[cfg(test)]
pub(crate) mod moved_args_tests;
#[cfg(test)]
pub(crate) mod moved_path_tests;
#[cfg(test)]
pub(crate) mod narrow_keep_tests;
#[cfg(test)]
pub(crate) mod narrows_tests;
#[cfg(test)]
pub(crate) mod no_file_listed_tests;
#[cfg(test)]
pub(crate) mod no_file_match_tests;
#[cfg(test)]
pub(crate) mod no_file_rules_listed_tests;
#[cfg(test)]
pub(crate) mod no_file_under_tests;
#[cfg(test)]
pub(crate) mod no_script_tests;
#[cfg(test)]
pub(crate) mod not_available_cause_of_tests;
#[cfg(test)]
pub(crate) mod not_on_path_why_tests;
#[cfg(test)]
pub(crate) mod not_unicode_path;
#[cfg(test)]
pub(crate) mod operand_tests;
#[cfg(test)]
pub(crate) mod outside_tests;
#[cfg(test)]
pub(crate) mod own_copy_tests;
#[cfg(test)]
pub(crate) mod package_cut_tests;
#[cfg(test)]
pub(crate) mod parse_failed_tests;
#[cfg(test)]
pub(crate) mod path_batches_tests;
#[cfg(test)]
pub(crate) mod paths_given_tests;
#[cfg(test)]
pub(crate) mod pick_at_tests;
#[cfg(test)]
pub(crate) mod printed_start_tests;
#[cfg(test)]
pub(crate) mod probed_version_tests;
#[cfg(test)]
pub(crate) mod proc_error_copy_tests;
#[cfg(test)]
pub(crate) mod ran_tests;
#[cfg(test)]
pub(crate) mod read_code_list_tests;
#[cfg(test)]
pub(crate) mod refuse_unread_tests;
#[cfg(test)]
pub(crate) mod refused_tests;
#[cfg(test)]
pub(crate) mod rel_to_folder_tests;
#[cfg(test)]
pub(crate) mod replayed_run_tests;
#[cfg(test)]
pub(crate) mod resolved_program_tests;
#[cfg(test)]
pub(crate) mod rewritten_compile_commands_tests;
#[cfg(test)]
pub(crate) mod rewritten_compile_flags_tests;
#[cfg(test)]
pub(crate) mod root_holding_tests;
#[cfg(test)]
pub(crate) mod rule_availability_in_tests;
#[cfg(test)]
pub(crate) mod rule_host_tests;
#[cfg(test)]
pub(crate) mod rule_params_tests;
#[cfg(test)]
pub(crate) mod rule_reads_tests;
#[cfg(test)]
pub(crate) mod rule_run_of_tests;
#[cfg(test)]
pub(crate) mod run_group_tests;
#[cfg(test)]
pub(crate) mod run_pass_tests;
#[cfg(test)]
pub(crate) mod run_rules_at_base_tests;
#[cfg(test)]
pub(crate) mod run_rules_listed_tests;
#[cfg(test)]
pub(crate) mod run_rules_versioned_at_tests;
#[cfg(test)]
pub(crate) mod runs_apart_tests;
#[cfg(test)]
pub(crate) mod sets_dir_threshold_tests;
#[cfg(test)]
pub(crate) mod shared_cmd_tests;
#[cfg(test)]
pub(crate) mod shared_groups_tests;
#[cfg(test)]
pub(crate) mod shares_with_tests;
#[cfg(test)]
pub(crate) mod skipped_from_tests;
#[cfg(test)]
pub(crate) mod stop_text_tests;
#[cfg(test)]
pub(crate) mod stop_unless_outside_repository_tests;
#[cfg(test)]
pub(crate) mod stopped_tests;
#[cfg(test)]
pub(crate) mod too_long_tests;
#[cfg(test)]
pub(crate) mod too_many_lines_tests;
#[cfg(test)]
pub(crate) mod top_or_folder_tests;
#[cfg(test)]
pub(crate) mod unavailable_tests;
#[cfg(test)]
pub(crate) mod under_only_tests;
#[cfg(test)]
pub(crate) mod union_args_tests;
#[cfg(test)]
pub(crate) mod union_operands_tests;
#[cfg(test)]
pub(crate) mod unknown_rule_run_tests;
#[cfg(test)]
pub(crate) mod unreadable_why_tests;
#[cfg(test)]
pub(crate) mod unrun_tests;
#[cfg(test)]
pub(crate) mod untracked_range_end_tests;
#[cfg(test)]
pub(crate) mod version_in_tests;
#[cfg(test)]
pub(crate) mod version_with_tests;
#[cfg(test)]
pub(crate) mod widened_only_tests;
#[cfg(test)]
pub(crate) mod windows_path_tests;
#[cfg(test)]
pub(crate) mod worker_control_tests;
#[cfg(test)]
pub(crate) mod worker_launch_tests;
#[cfg(test)]
pub(crate) mod with_paths_tests;
#[cfg(test)]
mod cargo_config_paths_tests;
#[cfg(test)]
pub(crate) mod cargo_inputs_tests;
#[cfg(test)]
mod cargo_worker_jobs_tests;
#[cfg(test)]
pub(crate) mod change_of_tests;
#[cfg(test)]
pub(crate) mod fake_copy;
#[cfg(test)]
pub(crate) mod fake_top;
#[cfg(test)]
pub(crate) mod listed_in_folder_tests;
#[cfg(test)]
pub(crate) mod program_for_tests;
#[cfg(test)]
mod pylint_ini_jobs_tests;
#[cfg(test)]
mod pylint_worker_jobs_tests;
#[cfg(test)]
pub(crate) mod repo_top_tests;
#[cfg(test)]
pub(crate) mod repo_top_or_none_tests;
#[cfg(test)]
pub(crate) mod rule_folder_tests;
#[cfg(test)]
pub(crate) mod rule_folder_or_why_tests;
#[cfg(test)]
pub(crate) mod source_files_tests;
#[cfg(test)]
pub(crate) mod text_line_count_tests;
