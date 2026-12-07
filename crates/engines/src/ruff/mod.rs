//! The ruff adapter: the ruff entry (its `ruff check` command, the checks it refuses, ruff's unknown-selector words),
//! the reader of its JSON output, the files it checks when it walks a folder (`is_ruff_file`), and the folders it is
//! given for a narrowed check (`ruff_folders`).

mod is_ruff_file;
mod parse_ruff;
mod ruff_entry;
mod ruff_folders;
mod ruff_refusal;
mod ruff_selects;
mod unknown_selector;

#[cfg(test)]
mod is_ruff_file_tests;
#[cfg(test)]
mod parse_ruff_tests;
#[cfg(test)]
mod ruff_entry_tests;
#[cfg(test)]
mod ruff_folders_tests;
#[cfg(test)]
mod ruff_refusal_tests;
#[cfg(test)]
mod ruff_selects_tests;
#[cfg(test)]
mod unknown_selector_tests;

pub(crate) use is_ruff_file::is_ruff_file;
pub use parse_ruff::parse_ruff;
pub use ruff_entry::RUFF;
pub(crate) use ruff_folders::ruff_folders;
pub(crate) use ruff_refusal::ruff_refusal;
pub(crate) use ruff_selects::ruff_selects;
pub(crate) use unknown_selector::unknown_selector;
