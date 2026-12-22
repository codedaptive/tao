use super::availability_at::availability_at;
use super::git_blob_at::git_blob_at;
use super::git_commit_details::git_commit_details;
use super::git_commit_signature::git_commit_signature;
use super::git_commits_between::git_commits_between;
use super::git_rev_parse::git_rev_parse;
use super::git_toplevel::git_toplevel;
use super::real_ports::real_ports;
use super::rule_availability_at::rule_availability_at;
use super::rule_file_on_disk::rule_file_on_disk;
use super::version_at::version_at;
use super::RulesWorld;
use ports::Clock;
use std::path::Path;

impl RulesWorld<'static> {
    pub fn real() -> RulesWorld<'static> {
        let ports = real_ports();
        RulesWorld {
            toplevel: &git_toplevel,
            exists: &Path::is_file,
            read: &rule_file_on_disk,
            availability: Box::leak(Box::new(move |rule: &rules::Rule, folder: &Path| {
                rule_availability_at(rule, folder, ports)
            })),
            installed: Box::leak(Box::new(move |engine, folder: &Path| {
                availability_at(engine, folder, ports)
            })),
            version: Box::leak(Box::new(move |engine, folder: &Path| {
                version_at(engine, folder, ports)
            })),
            now: &|| host::SystemClock::new().wall_secs(),
            rev_parse: &git_rev_parse,
            blob_at: &git_blob_at,
            commits_between: &git_commits_between,
            commit_details: &git_commit_details,
            commit_signature: &git_commit_signature,
            now_bytes: &now_bytes,
            no_file_rules: Box::leak(Box::new(move |file: &rules::RuleFile, repo: &Path| {
                engines::no_file_rules(file, repo, ports)
            })),
            ruff_project_rule: Box::leak(Box::new(move |file: &rules::RuleFile, repo: &Path| {
                engines::ruff::ruff_project_rule_read(file, repo, ports)
            })),
        }
    }
}

/// The file's bytes in the working tree; None when it cannot be read.
fn now_bytes(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}
