mod fake_repo;
mod fake_repo_call;
mod fake_repo_calls;
mod fake_repo_commit;
mod fake_repo_commit_of;
mod fake_repo_copy;
mod fake_repo_copy_mut;
mod fake_repo_full_hex;
mod fake_repo_history;
mod fake_repo_injected;
mod fake_repo_new;
mod fake_repo_repo;
mod fake_repo_revision_entry;
mod fake_repo_top_of;
mod fake_repo_with_added_lines;
mod fake_repo_with_changes;
mod fake_repo_with_commit;
mod fake_repo_with_copy;
mod fake_repo_with_entries;
mod fake_repo_with_failure;
mod fake_repo_with_file;
mod fake_repo_with_folder;
mod fake_repo_with_name;
mod fake_repo_with_signature;
mod fake_repo_working_copy;
mod repo_contract;
mod repo_contract_init;
mod repo_contract_read_no_follow;
mod repo_contract_upper_case;
mod repo_scenario;
mod repo_scenario_ignored_folders;
mod repo_scenario_untracked_paths;

pub use fake_repo::FakeRepo;
pub use fake_repo_call::RepoCall;
pub use repo_contract::repo_contract;
pub use repo_scenario::RepoScenario;

#[cfg(test)]
mod repo_contract_tests;
#[cfg(test)]
mod fake_repo_calls_tests;
#[cfg(test)]
mod fake_repo_full_hex_tests;
#[cfg(test)]
mod fake_repo_repo_tests;
#[cfg(test)]
mod fake_repo_with_entries_tests;
#[cfg(test)]
mod fake_repo_with_failure_tests;
