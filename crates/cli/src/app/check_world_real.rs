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
use super::real_ports::real_ports;
use super::ruff_not_read_at::ruff_not_read_at;
use super::rule_file_on_disk::rule_file_on_disk;
use super::{BaseError, CheckWorld};
use crate::home_folder::home_folder;
use crate::StateBound;
use report::{ApprovalCheck, Oid, Report, ReportError};
use rules::{Finding, RuleFile, RuleOutcome};
use std::path::Path;

fn build_report_real(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: Option<(&Path, &Oid)>,
    no_files: Vec<(String, String)>,
    check: &ApprovalCheck,
) -> Result<Report, ReportError> {
    report::build_report_with_no_files_checked(
        rules, outcomes, base, no_files, check,
        &repo_git::GitRepo::default(), &host::Disk, &host::SystemClock::new(),
    )
}

fn build_report_compared_real(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: (&Path, &Oid),
    base_findings: Vec<Finding>,
    no_files: Vec<(String, String)>,
    check: &ApprovalCheck,
) -> Result<Report, ReportError> {
    report::build_report_compared_checked(
        rules, outcomes, base, base_findings, no_files, check,
        &repo_git::GitRepo::default(), &host::Disk, &host::SystemClock::new(),
    )
}

impl CheckWorld<'static> {
    pub fn real() -> CheckWorld<'static> {
        CheckWorld {
            toplevel: &git_toplevel,
            exists: &Path::is_file,
            read: &rule_file_on_disk,
            rev_parse: &git_rev_parse,
            run_rules: &|file, repo, only, base| {
                engines::run_rules_versioned_at(file, repo, only, base, real_ports())
            },
            run_rules_at_base: &|file, repo, only, base, ids| {
                engines::run_rules_at_base(file, repo, only, base, ids, real_ports())
            },
            availability: &availability_at,
            ruff_project_rule: &|file, repo| {
                engines::ruff::ruff_project_rule_read(file, repo, real_ports())
            },
            ruff_not_read: &ruff_not_read_at,
            silenced_by_settings: &|file, rule_file, repo, only, checked| {
                engines::ruff::silenced_by_settings(file, rule_file, repo, only, checked, real_ports())
            },
            build_report: &build_report_real,
            build_report_compared: &build_report_compared_real,
            approvals: &approvals,
            home: &home_folder,
            now: &now_secs,
            env: &env,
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

/// The environment variable `name` (lossy UTF-8); None when it is unset.
fn env(name: &str) -> Option<String> {
    std::env::var_os(name).map(|v| v.to_string_lossy().into_owned())
}
