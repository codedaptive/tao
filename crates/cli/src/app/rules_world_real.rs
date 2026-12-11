//! `RulesWorld::real`: the world wired to the real git, disk, engines and clock.

use super::availability_at::availability_at;
use super::git_blob_at::git_blob_at;
use super::git_commit_details::git_commit_details;
use super::git_commit_signature::git_commit_signature;
use super::git_commits_between::git_commits_between;
use super::git_rev_parse::git_rev_parse;
use super::git_toplevel::git_toplevel;
use super::now_secs::now_secs;
use super::version_at::version_at;
use super::RulesWorld;
use rules::RuleFile;
use std::path::Path;

impl RulesWorld<'static> {
    /// The world wired to the real git (through ccvcslib), disk, PATH and clock: `git_toplevel`, `Path::is_file`,
    /// `RuleFile::read`, `availability_at`, `version_at`, `now_secs`, `git_rev_parse`, `git_blob_at`,
    /// `git_commits_between`, `git_commit_details`, `git_commit_signature`, a working-tree file read (`std::fs::read`,
    /// None on any error), `engines::no_file_rules` and `engines::ruff::ruff_project_rule`. `run` uses it; tests of
    /// `run_rules` pass closures instead.
    pub fn real() -> RulesWorld<'static> {
        RulesWorld {
            toplevel: &git_toplevel,
            exists: &Path::is_file,
            read: &RuleFile::read,
            availability: &availability_at,
            version: &version_at,
            now: &now_secs,
            rev_parse: &git_rev_parse,
            blob_at: &git_blob_at,
            commits_between: &git_commits_between,
            commit_details: &git_commit_details,
            commit_signature: &git_commit_signature,
            now_bytes: &now_bytes,
            no_file_rules: &engines::no_file_rules,
            ruff_project_rule: &engines::ruff::ruff_project_rule,
        }
    }
}

/// The file's bytes in the working tree; None when it cannot be read.
fn now_bytes(path: &Path) -> Option<Vec<u8>> {
    std::fs::read(path).ok()
}
