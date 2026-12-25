//! The clippy adapter: the clippy entry (its `cargo clippy` command, its `allow` param and its refusal of rustdoc
//! lints), the flow that finds the Cargo root and the workspace root, the `clippy-driver -W help` and
//! `cargo locate-project` commands and their readers, the narrowing of its run to the default-member Cargo packages
//! holding the paths a check is given (`package_cmd`) and whether clippy reads no configuration file of the
//! repository's own (`clippy_conf_free`), both through the cargo-metadata adapter's `cargo metadata` command and reader, the reader of
//! clippy's output, what tells a lint group and an unlisted name from one lint, and whether a file is a Rust source
//! (`is_rust_source`). The toolchain's lints and lint groups come from the toolchain itself (`-W help` in the Cargo
//! root), never from a list kept here, so a group a newer toolchain adds is still refused and a lint it adds is still
//! taken.

mod allow_names_check;
mod build_error_lines;
mod cargo_root;
mod cargo_root_with;
mod clippy_conf_free;
mod clippy_entry;
mod clippy_reads;
mod clippy_refusal;
mod clippy_answered;
mod clippy_matches;
#[cfg(test)]
mod clippy_matches_tests;
mod not_taken;
#[cfg(test)]
mod not_taken_tests;
mod help_names;
mod hits_clippy;
mod is_rust_source;
mod known_lint;
mod lint_group;
mod lint_groups_cmd;
mod locate_workspace_cmd;
mod package_cmd;
mod parse_clippy;
mod parse_lint_groups;
mod parse_lints;
mod parse_locate_workspace;
mod clippy_records;
mod code;
mod error_line;
mod member_of;
mod message;
mod read_record;
mod record;
mod record_answers;
mod rejection;
mod span;

#[cfg(test)]
mod allow_names_check_tests;
#[cfg(test)]
mod build_error_lines_tests;
#[cfg(test)]
mod cargo_root_tests;
#[cfg(test)]
mod cargo_root_with_tests;
#[cfg(test)]
mod clippy_conf_free_tests;
#[cfg(test)]
mod clippy_entry_tests;
#[cfg(test)]
mod clippy_reads_tests;
#[cfg(test)]
mod clippy_refusal_tests;
#[cfg(test)]
mod clippy_answered_tests;
#[cfg(test)]
mod error_line_tests;
#[cfg(test)]
mod help_names_tests;
#[cfg(test)]
mod hits_clippy_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod is_rust_source_tests;
#[cfg(test)]
mod known_lint_tests;
#[cfg(test)]
mod lint_group_tests;
#[cfg(test)]
mod lint_groups_cmd_tests;
#[cfg(test)]
mod member_of_tests;
#[cfg(test)]
mod locate_workspace_cmd_tests;
#[cfg(test)]
mod package_cmd_tests;
#[cfg(test)]
mod parse_clippy_tests;
#[cfg(test)]
mod parse_lint_groups_tests;
#[cfg(test)]
mod parse_lints_tests;
#[cfg(test)]
mod parse_locate_workspace_tests;
#[cfg(test)]
mod clippy_records_tests;
#[cfg(test)]
mod read_record_tests;
#[cfg(test)]
mod record_answers_tests;

pub(crate) use allow_names_check::allow_names_check;
pub(crate) use build_error_lines::build_error_lines;
pub(crate) use cargo_root::cargo_root;
use cargo_root_with::cargo_root_with;
pub(crate) use clippy_conf_free::clippy_conf_free;
pub use clippy_entry::CLIPPY;
pub(crate) use clippy_reads::clippy_reads;
use clippy_refusal::clippy_refusal;
pub(crate) use not_taken::not_taken;
pub(crate) use clippy_matches::clippy_matches;
pub(crate) use clippy_answered::clippy_answered;
pub(crate) use help_names::help_names;
pub(crate) use hits_clippy::hits_clippy;
pub(crate) use is_rust_source::is_rust_source;
pub(crate) use known_lint::known_lint;
pub(crate) use lint_group::lint_group;
pub(crate) use lint_groups_cmd::lint_groups_cmd;
pub use locate_workspace_cmd::locate_workspace_cmd;
pub(crate) use package_cmd::package_cmd;
pub use parse_clippy::parse_clippy;
pub(crate) use parse_lint_groups::parse_lint_groups;
pub(crate) use parse_lints::parse_lints;
pub use parse_locate_workspace::parse_locate_workspace;
pub(crate) use clippy_records::clippy_records;
pub(crate) use code::Code;
pub(crate) use error_line::error_line;
pub(crate) use member_of::member_of;
pub(crate) use message::Message;
pub(crate) use read_record::read_record;
pub(crate) use record::Record;
pub(crate) use rejection::Rejection;
pub(crate) use span::Span;
