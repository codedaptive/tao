mod gitleaks_reads;
mod extend_chain;
mod allowlist_key;
mod config_held;
mod config_text;
mod config_why;
mod error_lines;
mod gitleaks_config;
mod gitleaks_entry;
mod gitleaks_ignore;
mod gitleaks_refusal;
mod gitleaks_sources;
mod ignore_listed;
mod ignore_text;
mod ignore_unreadable_why;
mod parse_gitleaks;
mod run_gitleaks;
mod settings_held;
mod suppression_why;
mod unknown_rule_id;

#[cfg(test)]
mod gitleaks_reads_tests;
#[cfg(test)]
mod extend_chain_tests;
#[cfg(test)]
mod allowlist_key_tests;
#[cfg(test)]
mod config_held_tests;
#[cfg(test)]
mod config_text_tests;
#[cfg(test)]
mod config_why_tests;
#[cfg(test)]
mod error_lines_tests;
#[cfg(test)]
mod gitleaks_entry_tests;
#[cfg(test)]
mod gitleaks_refusal_tests;
#[cfg(test)]
mod gitleaks_sources_tests;
#[cfg(test)]
mod ignore_listed_tests;
#[cfg(test)]
mod ignore_text_tests;
#[cfg(test)]
mod ignore_unreadable_why_tests;
#[cfg(test)]
mod parse_gitleaks_tests;
#[cfg(test)]
mod run_gitleaks_tests;
#[cfg(test)]
mod settings_held_tests;
#[cfg(test)]
mod suppression_why_tests;
#[cfg(test)]
mod unknown_rule_id_tests;

pub(crate) use gitleaks_reads::gitleaks_reads;
pub(crate) use extend_chain::extend_chain;
pub(crate) use allowlist_key::allowlist_key;
pub(crate) use config_held::config_held;
pub(crate) use config_text::config_text;
pub(crate) use config_why::config_why;
pub(crate) use error_lines::error_lines;
pub(crate) use gitleaks_config::GITLEAKS_CONFIG;
pub use gitleaks_entry::GITLEAKS;
pub(crate) use gitleaks_ignore::GITLEAKS_IGNORE;
pub(crate) use gitleaks_refusal::gitleaks_refusal;
pub(crate) use gitleaks_sources::gitleaks_sources;
pub(crate) use ignore_listed::ignore_listed;
pub(crate) use ignore_text::ignore_text;
pub(crate) use ignore_unreadable_why::ignore_unreadable_why;
pub use parse_gitleaks::parse_gitleaks;
pub(crate) use run_gitleaks::run_gitleaks;
pub(crate) use settings_held::settings_held;
pub(crate) use suppression_why::suppression_why;
pub(crate) use unknown_rule_id::unknown_rule_id;
