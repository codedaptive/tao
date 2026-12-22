use super::approval_check_at::approval_check_at;
use super::availability_at::availability_at;
use super::commit_reads::CommitReads;
use super::env_text::env_text;
use super::git_blob_at::git_blob_at;
use super::git_commit_details::git_commit_details;
use super::git_commit_signature::git_commit_signature;
use super::git_commits_between::git_commits_between;
use super::git_rev_parse::git_rev_parse;
use super::git_toplevel::git_toplevel;
use super::real_ports::real_ports;
use super::ruff_not_read_at::ruff_not_read_at;
use super::rule_file_on_disk::rule_file_on_disk;
use super::{BaseError, CheckWorld};
use crate::home_folder::home_folder;
use crate::StateBound;
use ports::Clock;
use report::{ApprovalCheck, Oid, Report, ReportError};
use rules::{Finding, RelPath, RuleFile, RuleOutcome};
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
        let ports = real_ports();
        CheckWorld {
            toplevel: Box::leak(Box::new(move |dir: &Path| git_toplevel(ports.repo, dir))),
            exists: &Path::is_file,
            read: &rule_file_on_disk,
            rev_parse: Box::leak(Box::new(move |dir: &Path, name: &str| {
                git_rev_parse(ports.repo, dir, name)
            })),
            run_rules: Box::leak(Box::new(move |file: &RuleFile, repo: &Path, only: &[RelPath], base: Option<&str>| {
                engines::run_rules_versioned_at(file, repo, only, base, ports)
            })),
            run_rules_at_base: Box::leak(Box::new(move |file: &RuleFile, repo: &Path, only: &[RelPath], base: &str, ids: &[String]| {
                engines::run_rules_at_base(file, repo, only, base, ids, ports)
            })),
            availability: Box::leak(Box::new(move |engine, folder: &Path| {
                availability_at(engine, folder, ports)
            })),
            ruff_project_rule: Box::leak(Box::new(move |file: &RuleFile, repo: &Path| {
                engines::ruff::ruff_project_rule_read(file, repo, ports)
            })),
            ruff_not_read: Box::leak(Box::new(move |file: &RuleFile, repo: &Path, checked: &engines::CheckedRules| {
                ruff_not_read_at(file, repo, checked, ports)
            })),
            silenced_by_settings: Box::leak(Box::new(move |
                file: &RuleFile, rule_file: &Path, repo: &Path, only: &[RelPath], checked: &engines::CheckedRules,
            | {
                engines::ruff::silenced_by_settings(file, rule_file, repo, only, checked, ports)
            })),
            build_report: &build_report_real,
            build_report_compared: &build_report_compared_real,
            approvals: Box::leak(Box::new(move |path: &Path, now: &RuleFile, base: &Oid, rev: &str| {
                approvals(ports.repo, path, now, base, rev)
            })),
            home: &home_folder,
            now: &|| host::SystemClock::new().wall_secs(),
            env: &env,
            bound: StateBound::DEFAULT,
        }
    }
}

fn approvals(
    repo: &dyn ports::Repo,
    path: &Path,
    now: &RuleFile,
    base: &Oid,
    rev: &str,
) -> Result<ApprovalCheck, BaseError> {
    let reads = CommitReads {
        commits_between: &|dir, base, head| git_commits_between(repo, dir, base, head),
        commit_details: &|dir, oid| git_commit_details(repo, dir, oid),
        commit_signature: &|dir, oid| git_commit_signature(repo, dir, oid),
        blob_at: &|dir, oid, path| git_blob_at(repo, dir, oid, path),
    };
    approval_check_at(&reads, &|dir: &Path, name: &str| git_rev_parse(repo, dir, name), path, now, base, rev)
}

fn env(name: &str) -> Option<String> {
    env_text(std::env::var_os(name))
}
