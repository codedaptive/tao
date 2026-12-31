//! The crate-level in-crate zone integration tests (real filesystem); the integration group runs them with
//! `--lib integration::`. `link_folder` is the folder link these and the other modules' integration tests make.

mod base_copy_guard_tests;
mod change_of_tests;
mod checked_files_shellcheck_tests;
mod clippy_exclude_all_tests;
mod engine_hits_tests;
mod engine_reads_tests;
mod eslint_local_bin_tests;
mod files_in_folder_tests;
mod group_threshold_tests;
mod is_regular_file_tests;
mod link_beside_top_tests;
pub(crate) mod link_folder;
mod link_head_entries_tests;
mod listing_memo_tests;
mod no_file_under_tests;
mod program_for_tests;
mod write_compile_database_tests;
mod rule_folder_tests;
mod ruff_unknown_selector_tests;
mod run_rules_counted_tests;
mod run_rules_counted_with_group_tests;
mod run_rules_listed_conf_tests;
mod run_rules_listed_markdownlint_tests;
mod run_rules_tests;
mod run_rules_versioned_at_tests;
mod run_rules_versioned_with_tests;
mod run_stylelint_with_tests;
mod source_files_tests;
mod worker_ast_grep_tests;
mod worker_controls_tests;
#[cfg(windows)]
mod worker_windows_tests;
mod worker_extra_tests;
mod worker_precedence_tests;
mod worker_ripgrep_tests;
