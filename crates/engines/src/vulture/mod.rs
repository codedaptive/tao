//! The vulture adapter: the vulture entry (its command, the checks it refuses), the table of vulture's codes and
//! their messages, its flow with Python's warnings silenced and what git ignores left out (the ignored Python paths
//! git lists, and the `--exclude` argument made from them), the reader of its text output, and the files it checks
//! when it walks a folder (`is_vulture_file`).

mod exclude_arg;
mod ignored_entries;
mod ignored_python;
mod is_vulture_file;
mod parse_vulture;
mod run_vulture;
mod run_vulture_with;
mod vulture_entry;
mod vulture_kinds;
mod vulture_refusal;
mod code_of;
mod finding_of;
mod vulture_answered;

#[cfg(test)]
mod exclude_arg_tests;
#[cfg(test)]
mod ignored_entries_tests;
#[cfg(test)]
mod is_vulture_file_tests;
#[cfg(test)]
mod parse_vulture_tests;
#[cfg(test)]
mod run_vulture_with_tests;
#[cfg(test)]
mod vulture_entry_tests;
#[cfg(test)]
mod vulture_refusal_tests;
#[cfg(test)]
mod code_of_tests;
#[cfg(test)]
mod finding_of_tests;
#[cfg(test)]
mod vulture_answered_tests;

pub(crate) use exclude_arg::exclude_arg;
pub(crate) use ignored_entries::ignored_entries;
pub(crate) use ignored_python::ignored_python;
pub(crate) use is_vulture_file::is_vulture_file;
pub use parse_vulture::parse_vulture;
pub(crate) use run_vulture::run_vulture;
pub(crate) use run_vulture_with::run_vulture_with;
pub use vulture_entry::VULTURE;
pub(crate) use vulture_kinds::VULTURE_KINDS;
pub(crate) use vulture_refusal::vulture_refusal;
pub(crate) use vulture_answered::vulture_answered;
pub(crate) use code_of::code_of;
pub(crate) use finding_of::finding_of;
#[cfg(test)]
mod ignored_python_tests;
