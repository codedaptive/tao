//! The test-only bridge: declares each source file's sibling `_tests` module here so `lib.rs` stays within 150 lines.

#[path = "approval_check_tests.rs"]
mod approval_check_tests;
#[path = "approvals_report_tests.rs"]
mod approvals_report_tests;
#[path = "assemble_report_checked_tests.rs"]
mod assemble_report_checked_tests;
#[path = "base_mode_tests.rs"]
mod base_mode_tests;
#[path = "change_rule_ids_tests.rs"]
mod change_rule_ids_tests;
#[path = "counts_of_tests.rs"]
mod counts_of_tests;
#[path = "counts_tests.rs"]
mod counts_tests;
#[path = "covers_nothing_tests.rs"]
mod covers_nothing_tests;
#[path = "engine_version_tests.rs"]
mod engine_version_tests;
#[path = "expired_tests.rs"]
mod expired_tests;
#[path = "failed_tests.rs"]
mod failed_tests;
#[path = "fold_added_files_tests.rs"]
mod fold_added_files_tests;
#[path = "fold_untracked_tests.rs"]
mod fold_untracked_tests;
#[path = "folder_from_top_tests.rs"]
mod folder_from_top_tests;
#[path = "in_folder_tests.rs"]
mod in_folder_tests;
#[path = "keep_added_tests.rs"]
mod keep_added_tests;
#[path = "line_text_tests.rs"]
mod line_text_tests;
#[path = "not_applicable_tests.rs"]
mod not_applicable_tests;
#[path = "not_available_tests.rs"]
mod not_available_tests;
#[path = "oid_as_str_tests.rs"]
mod oid_as_str_tests;
#[path = "oid_display_tests.rs"]
mod oid_display_tests;
#[path = "oid_parse_tests.rs"]
mod oid_parse_tests;
#[path = "oid_tests.rs"]
mod oid_tests;
#[path = "out_of_play_tests.rs"]
mod out_of_play_tests;
#[path = "path_from_top_tests.rs"]
mod path_from_top_tests;
#[path = "pick_caused_tests.rs"]
mod pick_caused_tests;
#[path = "record_finding_tests.rs"]
mod record_finding_tests;
#[path = "render_text_tests.rs"]
mod render_text_tests;
#[path = "report_error_display_tests.rs"]
mod report_error_display_tests;
#[path = "report_error_source_tests.rs"]
mod report_error_source_tests;
#[path = "report_error_tests.rs"]
mod report_error_tests;
#[path = "report_tests.rs"]
mod report_tests;
#[path = "rule_count_tests.rs"]
mod rule_count_tests;
#[path = "rule_record_tests.rs"]
mod rule_record_tests;
#[path = "rule_state_tests.rs"]
mod rule_state_tests;
#[path = "rules_record_tests.rs"]
mod rules_record_tests;
#[path = "set_aside_why_tests.rs"]
mod set_aside_why_tests;
#[path = "silenced_by_rule_tests.rs"]
mod silenced_by_rule_tests;
#[path = "silenced_tests.rs"]
mod silenced_tests;
#[path = "slash_joined_tests.rs"]
mod slash_joined_tests;
#[path = "split_by_exceptions_tests.rs"]
mod split_by_exceptions_tests;
#[path = "stderr_tail_tests.rs"]
mod stderr_tail_tests;
#[path = "unverified_of_tests.rs"]
mod unverified_of_tests;
#[path = "unverified_tests.rs"]
mod unverified_tests;
#[path = "utc_date_tests.rs"]
mod utc_date_tests;
#[path = "utc_day_tests.rs"]
mod utc_day_tests;
