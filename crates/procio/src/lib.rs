#[cfg(any(windows, test))]
mod checked;
mod child_child_process;
mod child_process;
mod command_from;
mod effective_path;
mod first_in_dir;
mod has_path_separator;
mod is_executable;
#[cfg(unix)]
mod kill_group_cmd;
mod joined_outcome;
mod names_to_try;
mod pathext;
mod process_path_env;
mod procio;
mod procio_processes;
#[cfg(any(windows, test))]
mod resume_outcome;
#[cfg(any(windows, test))]
mod resumed;
mod run;
mod run_with;
mod spawn_error;
mod spawn_failed;
mod spawn_reader;
mod spawn_writer;
mod stop;
mod stopped;
mod system_clock;
mod system_clock_clock;
mod system_clock_default;
mod tree;
mod tree_kill;
mod tree_start;
mod wait_bounded;
mod wait_child;
mod wait_deadline;
mod which;
mod which_in_dir;
mod which_in_dir_with;
mod which_with;
#[cfg(windows)]
mod win32;

pub use ports::{Cmd, Output, ProcError};
pub use procio::Procio;
pub use run::run;
pub use which::which;
pub use which_in_dir::which_in_dir;

#[cfg(test)]
mod checked_tests;
#[cfg(test)]
mod command_from_tests;
#[cfg(test)]
mod effective_path_tests;
#[cfg(test)]
mod has_path_separator_tests;
#[cfg(all(test, unix))]
mod kill_group_cmd_tests;
#[cfg(test)]
mod joined_outcome_tests;
#[cfg(test)]
mod names_to_try_tests;
#[cfg(test)]
mod pathext_tests;
#[cfg(test)]
mod resume_outcome_tests;
#[cfg(test)]
mod resumed_tests;
#[cfg(test)]
mod spawn_error_tests;
#[cfg(test)]
mod spawn_failed_tests;
#[cfg(test)]
mod spawn_reader_tests;
#[cfg(test)]
mod spawn_writer_tests;
#[cfg(test)]
mod stop_tests;
#[cfg(test)]
mod stopped_tests;
#[cfg(test)]
mod system_clock_tests;
#[cfg(test)]
mod wait_bounded_tests;
#[cfg(test)]
mod wait_child_tests;
#[cfg(test)]
mod wait_deadline_tests;
#[cfg(test)]
mod which_tests;
