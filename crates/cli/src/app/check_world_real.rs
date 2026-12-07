//! `CheckWorld::real`: the world wired to the real git, disk, engines, report, approval check, home folder, clock,
//! CODETEAM_SESSION and the default bound.

use super::approval_check_at::approval_check_at;
use super::availability_at::availability_at;
use super::commit_reads::CommitReads;
use super::git_blob_at::git_blob_at;
use super::git_commit_details::git_commit_details;
use super::git_commit_signature::git_commit_signature;
use super::git_commits_between::git_commits_between;
use super::git_rev_parse::git_rev_parse;
use super::git_toplevel::git_toplevel;
use super::now_secs::now_secs;
use super::{BaseError, CheckWorld};
use crate::home_folder::home_folder;
use crate::StateBound;
use report::{ApprovalCheck, Oid};
use rules::RuleFile;
use std::path::Path;

impl CheckWorld<'static> {
    /// The real world: `git_toplevel`, `Path::is_file`, `RuleFile::read`, `git_rev_parse` (git through ccvcslib),
    /// `engines::run_rules_versioned_at`, `engines::run_rules_at_base`, `availability_at`,
    /// `report::build_report_with_no_files_checked`, `report::build_report_compared_checked`, `approvals`
    /// (`approval_check_at` over git through ccvcslib), the home folder (`home_folder`: HOME; USERPROFILE on Windows),
    /// the clock (`now_secs`), CODETEAM_SESSION (`session`) and `StateBound::DEFAULT`. Tests pass closures.
    pub fn real() -> CheckWorld<'static> {
        CheckWorld {
            toplevel: &git_toplevel,
            exists: &Path::is_file,
            read: &RuleFile::read,
            rev_parse: &git_rev_parse,
            run_rules: &engines::run_rules_versioned_at,
            run_rules_at_base: &engines::run_rules_at_base,
            availability: &availability_at,
            build_report: &report::build_report_with_no_files_checked,
            build_report_compared: &report::build_report_compared_checked,
            approvals: &approvals,
            home: &home_folder,
            now: &now_secs,
            session: &session,
            bound: StateBound::DEFAULT,
        }
    }
}

/// The approval check of the rule file at `path` against `base`, the `--base` given as `rev`, every git question
/// through ccvcslib.
fn approvals(path: &Path, now: &RuleFile, base: &Oid, rev: &str) -> Result<ApprovalCheck, BaseError> {
    let reads = CommitReads {
        commits_between: &git_commits_between,
        commit_details: &git_commit_details,
        commit_signature: &git_commit_signature,
        blob_at: &git_blob_at,
    };
    approval_check_at(&reads, &git_rev_parse, path, now, base, rev)
}

/// CODETEAM_SESSION from the environment (lossy UTF-8); None when it is unset.
fn session() -> Option<String> {
    std::env::var_os("CODETEAM_SESSION").map(|v| v.to_string_lossy().into_owned())
}
