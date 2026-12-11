//! cctao's output: the problem line, the next-step text, the `cctao rules` listing as text and as JSON (its
//! exceptions split into in force and expired), what `cctao rules --loosened` found (each entry with who made it and its
//! approval) as text and as JSON, and cctao
//! check's exit code, `--json` object, failed rules' stderr tails and savings estimate (its line and its `saved` JSON),
//! the `--version` line and the version and commit it shares with the telemetry line, and cctao baseline test's results
//! (each case's verdict and each rule's result), exit code, next-step text, text and `--json` object, and what
//! `cctao state` found under the home folder (its facts, its sizes) as text and as JSON, and what `cctao stats` summed
//! from the savings log (each repository's totals and the whole) as text and as JSON.

mod baseline_exit;
mod baseline_json;
mod baseline_next;
mod baseline_rule_result;
mod baseline_rule_result_verdict;
mod baseline_text;
mod case_verdict;
mod check_json;
mod entry;
mod exit_code;
mod failed_tails;
mod import_preview_text;
mod kept_facts;
mod keys_facts;
mod last_line;
mod log_facts;
mod loosened_json;
mod loosened_text;
mod loosening_entry;
mod next_step;
mod problem_line;
mod problems_json;
mod repository_total;
mod rule_count;
mod rules_json;
mod rules_text;
mod saved_json;
mod savings;
mod savings_from;
mod seen;
mod serde_name;
mod size_text;
mod split_exceptions;
mod state_facts;
mod state_json;
mod state_text;
mod stats_json;
mod stats_method;
mod stats_text;
mod stats_totals;
mod telemetry_bytes;
mod thousands;
mod tokens_saved_line;
mod version_after_name;
mod version_text;
mod who;

#[cfg(test)]
mod baseline_exit_tests;
#[cfg(test)]
mod baseline_json_tests;
#[cfg(test)]
mod baseline_next_tests;
#[cfg(test)]
mod baseline_rule_result_verdict_tests;
#[cfg(test)]
mod baseline_text_tests;
#[cfg(test)]
mod check_json_tests;
#[cfg(test)]
mod exit_code_tests;
#[cfg(test)]
mod failed_tails_tests;
#[cfg(test)]
mod import_preview_text_tests;
#[cfg(test)]
mod loosened_json_tests;
#[cfg(test)]
mod loosened_text_tests;
#[cfg(test)]
mod next_step_tests;
#[cfg(test)]
mod problem_line_tests;
#[cfg(test)]
mod problems_json_tests;
#[cfg(test)]
mod repository_total_tests;
#[cfg(test)]
mod rules_json_tests;
#[cfg(test)]
mod rules_text_tests;
#[cfg(test)]
mod saved_json_tests;
#[cfg(test)]
mod savings_from_tests;
#[cfg(test)]
mod serde_name_tests;
#[cfg(test)]
mod size_text_tests;
#[cfg(test)]
mod split_exceptions_tests;
#[cfg(test)]
mod state_json_tests;
#[cfg(test)]
mod state_text_tests;
#[cfg(test)]
mod stats_json_tests;
#[cfg(test)]
mod stats_text_tests;
#[cfg(test)]
mod stats_totals_tests;
#[cfg(test)]
mod telemetry_bytes_tests;
#[cfg(test)]
mod thousands_tests;
#[cfg(test)]
mod tokens_saved_line_tests;
#[cfg(test)]
mod version_after_name_tests;
#[cfg(test)]
mod version_text_tests;

pub use check_json::check_json;
pub use exit_code::exit_code;
pub use failed_tails::failed_tails;
pub use loosened_json::loosened_json;
pub use loosened_text::loosened_text;
pub use loosening_entry::LooseningEntry;
pub use next_step::next_step;
pub use problem_line::problem_line;
pub use problems_json::problems_json;
pub use rule_count::RuleCount;
pub use rules_json::rules_json;
pub use rules_text::rules_text;
pub use saved_json::saved_json;
pub use savings::Savings;
pub use savings_from::savings_from;
pub use tokens_saved_line::tokens_saved_line;
pub use version_text::version_text;
pub use who::Who;

pub(crate) use baseline_exit::baseline_exit;
pub(crate) use baseline_json::baseline_json;
pub(crate) use baseline_next::baseline_next;
pub(crate) use baseline_rule_result::BaselineRuleResult;
pub(crate) use baseline_text::baseline_text;
pub(crate) use case_verdict::CaseVerdict;
pub(crate) use serde_name::serde_name;
pub(crate) use entry::Entry;
pub(crate) use import_preview_text::import_preview_text;
pub(crate) use kept_facts::KeptFacts;
pub(crate) use keys_facts::KeysFacts;
pub(crate) use last_line::LastLine;
pub(crate) use log_facts::LogFacts;
pub(crate) use repository_total::RepositoryTotal;
pub(crate) use seen::Seen;
pub(crate) use state_facts::StateFacts;
pub(crate) use state_json::state_json;
pub(crate) use state_text::state_text;
pub(crate) use stats_json::stats_json;
pub(crate) use stats_text::stats_text;
pub(crate) use stats_totals::StatsTotals;
pub(crate) use thousands::thousands;
pub(crate) use version_after_name::version_after_name;
