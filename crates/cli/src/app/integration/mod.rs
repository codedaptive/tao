mod availability_at_tests;
mod home;
mod report_engines_tests;
mod run_check_covers_nothing_tests;
mod run_check_engines_tests;
mod run_check_home_tests;
mod run_check_kind_not_applicable_tests;
mod state_bound_tests;
// Windows needs admin rights or developer mode to create a file symlink.
#[cfg(unix)]
mod state_link_check_tests;
mod state_show_tests;
mod state_switch_tests;
mod stats_tests;
