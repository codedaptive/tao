//! The module that reads or writes cctao's files under the home folder: the user's config (the savings line and
//! recording switches) and the line's switch, the session picked from the environment, the savings log, each session's store of the runs it counted, the telemetry file, the
//! record of `cctao import ruff` (`imports.jsonl`), and the bound on what the state folder keeps.

mod append_log;
mod append_savings_log;
mod append_session_keys;
mod append_telemetry_line;
mod append_under_home;
mod config_path;
mod ensure_folder;
mod folder_under_home;
mod import_record;
mod import_record_line;
mod imports_file;
mod open_imports;
mod open_looked;
mod parse_user_config;
mod pick_session;
mod plain_session_name;
mod read_under_home;
mod read_user_config;
mod refusal;
mod restore_record_line;
mod same_file;
mod savings_line_on;
mod savings_log_line;
mod session_keys;
mod sessions_folders;
mod set_state_line;
mod state_bound;
mod sweep_keys;
mod telemetry_line;
mod telemetry_run;
mod try_append_under_home;
mod user_config;
mod utc_rfc3339;
mod write_state_switch;
mod written_file;

#[cfg(test)]
mod config_path_tests;
#[cfg(test)]
mod import_record_line_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod open_imports_tests;
#[cfg(test)]
mod parse_user_config_tests;
#[cfg(test)]
mod pick_session_tests;
#[cfg(test)]
mod plain_session_name_tests;
#[cfg(test)]
mod read_user_config_tests;
#[cfg(test)]
mod refusal_tests;
#[cfg(test)]
mod restore_record_line_tests;
#[cfg(test)]
mod savings_line_on_tests;
#[cfg(test)]
mod savings_log_line_tests;
#[cfg(test)]
mod set_state_line_tests;
#[cfg(test)]
mod state_bound_tests;
#[cfg(test)]
mod telemetry_line_tests;
#[cfg(test)]
mod utc_rfc3339_tests;

use append_log::append_log;
pub use append_savings_log::append_savings_log;
pub(crate) use append_session_keys::append_session_keys;
pub(crate) use append_telemetry_line::append_telemetry_line;
pub(crate) use append_under_home::append_under_home;
pub(crate) use config_path::config_path;
use ensure_folder::ensure_folder;
pub(crate) use folder_under_home::folder_under_home;
pub(crate) use import_record::ImportRecord;
pub(crate) use import_record_line::import_record_line;
pub(crate) use imports_file::IMPORTS_FILE;
pub(crate) use open_imports::open_imports;
use open_looked::open_looked;
use parse_user_config::parse_user_config;
pub(crate) use pick_session::pick_session;
pub(crate) use plain_session_name::plain_session_name;
pub(crate) use read_under_home::read_under_home;
pub(crate) use read_user_config::read_user_config;
use refusal::refusal;
pub(crate) use restore_record_line::restore_record_line;
pub(crate) use same_file::same_file;
pub(crate) use savings_line_on::savings_line_on;
pub use savings_log_line::savings_log_line;
pub(crate) use session_keys::session_keys;
pub(crate) use sessions_folders::SESSIONS_FOLDERS;
use set_state_line::set_state_line;
pub use state_bound::StateBound;
use sweep_keys::sweep_keys;
pub(crate) use telemetry_line::telemetry_line;
pub(crate) use telemetry_run::TelemetryRun;
pub(crate) use try_append_under_home::try_append_under_home;
pub(crate) use user_config::UserConfig;
pub(crate) use utc_rfc3339::utc_rfc3339;
pub(crate) use write_state_switch::write_state_switch;
pub(crate) use written_file::WrittenFile;
