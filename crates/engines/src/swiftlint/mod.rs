mod config_missing;
mod nested_off_why;
mod parse_swiftlint;
mod run_swiftlint;
mod swiftlint_entry;
mod swiftlint_reads;
mod swiftlint_refusal;
mod unknown_rule;

#[cfg(test)]
mod config_missing_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod nested_off_why_tests;
#[cfg(test)]
mod parse_swiftlint_tests;
#[cfg(test)]
mod run_swiftlint_tests;
#[cfg(test)]
mod swiftlint_entry_tests;
#[cfg(test)]
mod swiftlint_reads_tests;
#[cfg(test)]
mod swiftlint_refusal_tests;
#[cfg(test)]
mod unknown_rule_tests;

pub(crate) use config_missing::config_missing;
pub(crate) use nested_off_why::nested_off_why;
pub use parse_swiftlint::parse_swiftlint;
pub(crate) use run_swiftlint::run_swiftlint;
pub use swiftlint_entry::SWIFTLINT;
pub(crate) use swiftlint_reads::swiftlint_reads;
pub(crate) use swiftlint_refusal::swiftlint_refusal;
pub(crate) use unknown_rule::unknown_rule;
