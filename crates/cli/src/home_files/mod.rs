//! The module that reads or writes cctao's files under the home folder: the savings switch and log, each session's
//! store of the runs it counted, and the telemetry file.

mod append_savings_log;
mod append_session_keys;
mod append_telemetry_line;
mod append_under_home;
mod parse_user_config;
mod plain_session_name;
mod read_under_home;
mod same_file;
mod savings_line_on;
mod savings_log_line;
mod session_keys;
mod sessions_folders;
mod telemetry_line;
mod telemetry_run;
mod utc_rfc3339;

#[cfg(test)]
mod plain_session_name_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod parse_user_config_tests;
#[cfg(test)]
mod savings_line_on_tests;
#[cfg(test)]
mod savings_log_line_tests;
#[cfg(test)]
mod telemetry_line_tests;
#[cfg(test)]
mod utc_rfc3339_tests;

pub use append_savings_log::append_savings_log;
pub(crate) use append_session_keys::append_session_keys;
pub(crate) use append_telemetry_line::append_telemetry_line;
pub(crate) use append_under_home::append_under_home;
pub(crate) use parse_user_config::parse_user_config;
pub(crate) use plain_session_name::plain_session_name;
pub(crate) use read_under_home::read_under_home;
pub(crate) use same_file::same_file;
pub use savings_line_on::savings_line_on;
pub use savings_log_line::savings_log_line;
pub(crate) use session_keys::session_keys;
pub(crate) use sessions_folders::SESSIONS_FOLDERS;
pub(crate) use telemetry_line::telemetry_line;
pub(crate) use telemetry_run::TelemetryRun;
pub(crate) use utc_rfc3339::utc_rfc3339;
