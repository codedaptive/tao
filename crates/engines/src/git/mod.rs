mod change_adds;
mod change_adds_hit;
mod change_adds_of;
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
mod line_ref;
mod line_refs_files;
mod line_refs_files_of;
mod line_refs_hit;
mod line_refs_in;
mod line_refs_listed;
mod line_refs_of;
mod line_refs_pattern;
mod line_refs_resolve;
mod read_line_refs;
mod ratio_hit;
mod read_change_adds;
mod read_co_change;
mod read_globs;
mod read_test_ratio;
mod rule_params;
mod run_change_adds_with;
mod run_co_change_with;
mod run_git;
mod run_git_with;
mod run_line_refs_with;
mod test_ratio;

#[cfg(test)]
mod change_adds_hit_tests;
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
mod line_refs_files_of_tests;
#[cfg(test)]
mod line_refs_hit_tests;
#[cfg(test)]
mod line_refs_in_tests;
#[cfg(test)]
mod line_refs_listed_tests;
#[cfg(test)]
mod line_refs_of_tests;
#[cfg(test)]
mod line_refs_pattern_tests;
#[cfg(test)]
mod line_refs_resolve_tests;
#[cfg(test)]
mod read_line_refs_tests;
#[cfg(test)]
mod ratio_hit_tests;
#[cfg(test)]
mod read_change_adds_tests;
#[cfg(test)]
mod read_co_change_tests;
#[cfg(test)]
mod read_globs_tests;
#[cfg(test)]
mod read_test_ratio_tests;
#[cfg(test)]
mod rule_params_tests;
#[cfg(test)]
mod run_change_adds_with_tests;
#[cfg(test)]
mod run_co_change_with_tests;
#[cfg(test)]
mod run_git_tests;
#[cfg(test)]
mod run_git_with_tests;
#[cfg(test)]
mod run_line_refs_with_tests;

pub(crate) use change_adds::ChangeAdds;
pub(crate) use change_adds_hit::change_adds_hit;
pub(crate) use change_adds_of::change_adds_of;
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
pub(crate) use line_ref::LineRef;
pub(crate) use line_refs_files::LineRefsFiles;
pub(crate) use line_refs_files_of::line_refs_files_of;
pub(crate) use line_refs_hit::line_refs_hit;
pub(crate) use line_refs_in::line_refs_in;
pub(crate) use line_refs_listed::line_refs_listed;
pub(crate) use line_refs_of::line_refs_of;
pub(crate) use line_refs_pattern::line_refs_pattern;
pub(crate) use line_refs_resolve::line_refs_resolve;
pub(crate) use read_line_refs::read_line_refs;
pub(crate) use ratio_hit::ratio_hit;
pub(crate) use read_change_adds::read_change_adds;
pub(crate) use read_co_change::read_co_change;
pub(crate) use read_globs::read_globs;
pub(crate) use read_test_ratio::read_test_ratio;
pub(crate) use rule_params::rule_params;
pub(crate) use run_change_adds_with::run_change_adds_with;
pub(crate) use run_co_change_with::run_co_change_with;
pub(crate) use run_git::run_git;
pub(crate) use run_git_with::run_git_with;
pub(crate) use run_line_refs_with::run_line_refs_with;
pub use test_ratio::TestRatio;
#[cfg(test)]
mod change_adds_of_tests;
#[cfg(test)]
mod co_change_of_tests;
