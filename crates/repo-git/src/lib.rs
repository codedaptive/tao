mod added_lines;
mod change_kind;
mod changed_path;
mod changes;
mod changes_since;
mod commit_details;
mod commit_signature;
mod git_repo;
mod git_repo_default;
mod git_repo_repo;
mod line_range;
mod nested_pin;
mod oid;
mod person;
mod probe_memo;
mod probe_memo_forget_tops;
mod probe_memo_probe_once;
mod read_no_follow_at_revision;
mod repo_error;
mod revision;
mod revision_entry_kind;
mod signature_verdict;
mod tracked_entry;
mod work_tree_state;

pub use git_repo::GitRepo;

#[cfg(test)]
mod added_lines_tests;
#[cfg(test)]
mod change_kind_tests;
#[cfg(test)]
mod changed_path_tests;
#[cfg(test)]
mod changes_tests;
#[cfg(test)]
mod changes_since_tests;
#[cfg(test)]
mod commit_details_tests;
#[cfg(test)]
mod commit_signature_tests;
#[cfg(test)]
mod git_repo_default_tests;
#[cfg(test)]
mod integration;
#[cfg(test)]
mod line_range_tests;
#[cfg(test)]
mod nested_pin_tests;
#[cfg(test)]
mod oid_tests;
#[cfg(test)]
mod person_tests;
#[cfg(test)]
mod probe_memo_forget_tops_tests;
#[cfg(test)]
mod probe_memo_probe_once_tests;
#[cfg(test)]
mod read_no_follow_at_revision_tests;
#[cfg(test)]
mod repo_error_tests;
#[cfg(test)]
mod revision_tests;
#[cfg(test)]
mod revision_entry_kind_tests;
#[cfg(test)]
mod signature_verdict_tests;
#[cfg(test)]
mod tracked_entry_tests;
#[cfg(test)]
mod work_tree_state_tests;
