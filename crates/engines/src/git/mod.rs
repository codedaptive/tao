//! The git entry (`GIT`), judging what a change since the base touches, by two checks. No source file is parsed.
//! `test_ratio` counts the lines a change adds, as test or code, and reports a change that adds too much test for its
//! code: its flow is `run_git_with`, its change read by the crate's `change_of`. `co_change` reports a change that
//! touches a file matching `changed` and none matching `with`: its flow is `run_co_change_with`, its change read by
//! `co_change_of`. Also the check refusal (`git_refusal`), the params' check (`git_params`) and their readers
//! (`rule_params`, `read_test_ratio`, `read_co_change`).

mod changed_files;
mod co_change;
mod co_change_hit;
mod co_change_of;
mod count_change;
mod counts;
mod first_added_lines;
mod git_entry;
mod git_reads;
mod git_params;
mod git_refusal;
mod ratio_hit;
mod read_co_change;
mod read_globs;
mod read_test_ratio;
mod rule_params;
mod run_co_change_with;
mod run_git;
mod run_git_with;
mod test_ratio;

#[cfg(test)]
mod changed_files_tests;
#[cfg(test)]
mod co_change_hit_tests;
#[cfg(test)]
mod count_change_tests;
#[cfg(test)]
mod first_added_lines_tests;
#[cfg(test)]
mod git_entry_tests;
#[cfg(test)]
mod git_reads_tests;
#[cfg(test)]
mod git_params_tests;
#[cfg(test)]
mod git_refusal_tests;
#[cfg(test)]
mod ratio_hit_tests;
#[cfg(test)]
mod read_co_change_tests;
#[cfg(test)]
mod read_globs_tests;
#[cfg(test)]
mod read_test_ratio_tests;
#[cfg(test)]
mod rule_params_tests;
#[cfg(test)]
mod run_co_change_with_tests;
#[cfg(test)]
mod run_git_tests;
#[cfg(test)]
mod run_git_with_tests;

pub(crate) use changed_files::changed_files;
pub(crate) use co_change::CoChange;
pub(crate) use co_change_hit::co_change_hit;
pub(crate) use co_change_of::co_change_of;
pub(crate) use count_change::count_change;
pub use counts::Counts;
pub(crate) use first_added_lines::first_added_lines;
pub use git_entry::GIT;
pub(crate) use git_reads::git_reads;
pub(crate) use git_params::git_params;
pub(crate) use git_refusal::git_refusal;
pub(crate) use ratio_hit::ratio_hit;
pub(crate) use read_co_change::read_co_change;
pub(crate) use read_globs::read_globs;
pub(crate) use read_test_ratio::read_test_ratio;
pub(crate) use rule_params::rule_params;
pub(crate) use run_co_change_with::run_co_change_with;
pub(crate) use run_git::run_git;
pub(crate) use run_git_with::run_git_with;
pub use test_ratio::TestRatio;
