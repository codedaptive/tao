mod parse_ripgrep;
mod ripgrep_batches;
mod ripgrep_cmd;
mod ripgrep_entry;
mod ripgrep_params;
mod ripgrep_text;
mod run_ripgrep;

#[cfg(test)]
mod parse_ripgrep_tests;
#[cfg(test)]
mod ripgrep_batches_tests;
#[cfg(test)]
mod ripgrep_cmd_tests;
#[cfg(test)]
mod ripgrep_entry_tests;
#[cfg(test)]
mod ripgrep_params_tests;
#[cfg(test)]
mod ripgrep_text_tests;

pub use parse_ripgrep::parse_ripgrep;
pub(crate) use ripgrep_batches::{ripgrep_batches, BUDGET};
pub(crate) use ripgrep_cmd::ripgrep_cmd;
pub use ripgrep_entry::RIPGREP;
pub(crate) use ripgrep_params::ripgrep_params;
pub(crate) use ripgrep_text::ripgrep_text;
pub(crate) use run_ripgrep::run_ripgrep;
