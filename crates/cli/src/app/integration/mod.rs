mod availability_at_tests;
mod rule_availability_at_tests;
// The report's engines cut to `engine` and `version`, shared with the validation and world targets.
#[path = "../../../tests/validation/engine_fields.rs"]
mod engine_fields;
mod home;
mod home_drop;
mod home_new;
mod import_restore_tests;
mod uninstall_restore_tests;
mod report_engines_tests;
mod ruff_not_read_at_tests;
mod run_check_covers_nothing_tests;
mod run_check_engines_tests;
mod run_check_home_tests;
mod run_check_kind_not_applicable_tests;
mod settings_file_at_tests;
mod settings_bytes_at_tests;
mod state_bound_tests;
// Windows needs admin rights or developer mode to create a file symlink.
#[cfg(unix)]
mod state_link_check_tests;
mod state_show_tests;
mod state_switch_tests;
mod stats_tests;
