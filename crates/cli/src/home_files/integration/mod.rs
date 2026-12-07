//! The home_files tests that touch a disk home folder the test made; run by GROUP=integration.

mod append_savings_log_tests;
mod ensure_folder_tests;
mod folder_link;
mod read_under_home_tests;
mod read_user_config_tests;
// Junctions exercise Windows reparse-point metadata without requiring symlink privileges.
#[cfg(windows)]
mod reparse_look_tests;
// It tests the device-and-inode comparison, which exists only on unix: off unix same_file has no identity to compare
// and returns true.
#[cfg(unix)]
mod same_file_tests;
