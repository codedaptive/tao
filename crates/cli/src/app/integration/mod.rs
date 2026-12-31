mod availability_at_tests;
mod canonical_folder_tests;
mod config_relocate_tests;
mod home_config_selection_tests;
mod version_at_tests;
mod rule_availability_at_tests;
// The report's engines cut to `engine` and `version`, shared with the validation and world targets.
#[path = "../../../tests/validation/engine_fields.rs"]
mod engine_fields;
mod home;
mod home_drop;
mod home_new;
mod baseline_world_real_tests;
mod gather_log_facts_tests;
mod gather_state_tests;
mod git_blob_at_tests;
mod import_ruff_tests;
mod look_tests;
mod move_settings_tests;
mod plan_import_tests;
mod read_record_text_tests;
mod remove_case_tests;
mod remove_running_binary_tests;
#[path = "../../../tests/support/real_clock.rs"]
mod real_clock;
#[path = "../../../tests/support/real_ports.rs"]
mod real_ports;
#[path = "../../../tests/support/real_report_ports.rs"]
mod real_report_ports;
mod parse_rule_file_at_tests;
mod approval_check_of_tests;
mod loosened_entries_tests;
mod append_telemetry_tests;
mod import_restore_tests;
mod uninstall_restore_tests;
mod rule_file_on_disk_tests;
mod ruff_not_read_at_tests;
mod check_clippy_20_members_tests;
mod check_clippy_first_error_tests;
mod check_uncertain_tests;
mod run_check_covers_nothing_tests;
mod run_check_engines_tests;
mod run_check_home_tests;
mod run_check_kind_not_applicable_tests;
mod run_check_not_available_tests;
pub(super) mod run_check_savings_tests;
mod settings_file_at_tests;
mod settings_bytes_at_tests;
mod state_bound_tests;
// Windows needs admin rights or developer mode to create a file symlink.
#[cfg(unix)]
mod state_link_check_tests;
#[cfg(windows)]
mod state_link_read_windows_tests;
mod state_show_tests;
mod state_dispatch_tests;
mod state_switch_tests;
mod stats_tests;
mod home_new_tests;
mod read_history_tests;
mod approval_check_at_tests;
mod check_report_tests;
mod check_overrides_tests;
mod read_base_rule_file_tests;
mod run_baseline_test_tests;
mod run_case_tests;
mod run_change_case_tests;
mod run_install_tests;
mod run_uninstall_tests;
mod state_swap_install_tests;
mod state_swap_uninstall_tests;
mod ruff_settings_fallback_tests;
mod check_world_real_tests;
mod regular_file_refusal_tests;
mod restore_import_tests;
mod run_import_tests;
mod run_loosened_tests;
mod run_stats_tests;
mod write_import_tests;
#[cfg(unix)]
mod worker_limits_tests;
