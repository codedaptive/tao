//! The cargo-audit adapter: its entry (`CARGO_AUDIT`) and the flow it runs for one rule, the refusal of a check that
//! is not an advisory id or kind, the reader of its JSON report, its command, where its advisory database is (under
//! the home folder the crate's `HOME_VAR` names when CARGO_HOME is not set), whether that database holds an id, the
//! no-file outcome of a folder without a Cargo.lock in the rule's paths, and the name of the one file it reads
//! (`CARGO_LOCK`).

mod advisory_db;
mod cargo_audit_cmd;
mod cargo_audit_entry;
mod cargo_audit_reads;
mod cargo_audit_refusal;
mod cargo_lock;
mod has_lock;
mod known_advisory;
mod lock_listed;
mod parse_cargo_audit;
mod run_cargo_audit;
mod cargo_audit_unanswered;

#[cfg(test)]
mod advisory_db_tests;
#[cfg(test)]
mod cargo_audit_cmd_tests;
#[cfg(test)]
mod cargo_audit_entry_tests;
#[cfg(test)]
mod cargo_audit_reads_tests;
#[cfg(test)]
mod cargo_audit_refusal_tests;
#[cfg(test)]
mod lock_listed_tests;
#[cfg(test)]
mod parse_cargo_audit_tests;
#[cfg(test)]
mod cargo_audit_unanswered_tests;

pub(crate) use advisory_db::advisory_db;
pub use cargo_audit_cmd::cargo_audit_cmd;
pub use cargo_audit_entry::CARGO_AUDIT;
pub(crate) use cargo_audit_reads::cargo_audit_reads;
pub(crate) use cargo_audit_refusal::cargo_audit_refusal;
pub(crate) use cargo_lock::CARGO_LOCK;
pub(crate) use has_lock::has_lock;
pub(crate) use known_advisory::known_advisory;
pub(crate) use lock_listed::lock_listed;
pub use parse_cargo_audit::parse_cargo_audit;
pub(crate) use run_cargo_audit::run_cargo_audit;
pub(crate) use cargo_audit_unanswered::cargo_audit_unanswered;
