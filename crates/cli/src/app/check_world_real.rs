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
use super::ruff_not_read_at::ruff_not_read_at;
use super::rule_file_on_disk::rule_file_on_disk;
use super::{BaseError, CheckWorld};
use crate::StateBound;
use report::{ApprovalCheck, Oid};
use rules::{RelPath, RuleFile};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

impl<'a> CheckWorld<'a> {
    pub fn real(
        ports: engines::EnginePorts<'a>,
        home: Option<PathBuf>,
        clock: &'a dyn ports::Clock,
    ) -> CheckWorld<'a> {
        CheckWorld {
            files: ports.files,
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
            build_report: Box::leak(Box::new(move |
                rules: &RuleFile, outcomes, base: Option<(&Path, &Oid)>, no_files, check: &ApprovalCheck,
            | {
                report::build_report_with_no_files_checked(
                    rules, outcomes, base, no_files, check,
                    &report::ReportPorts { repo: ports.repo, files: ports.files, clock },
                )
            })),
            build_report_compared: Box::leak(Box::new(move |
                rules: &RuleFile, outcomes, base: (&Path, &Oid), base_findings, no_files, check: &ApprovalCheck,
            | {
                report::build_report_compared_checked(
                    rules, outcomes, base, base_findings, no_files, check,
                    &report::ReportPorts { repo: ports.repo, files: ports.files, clock },
                )
            })),
            approvals: Box::leak(Box::new(move |path: &Path, now: &RuleFile, base: &Oid, rev: &str| {
                approvals(ports.repo, path, now, base, rev)
            })),
            home: Box::leak(Box::new(move || home.clone())),
            now: Box::leak(Box::new(move || clock.wall_secs())),
            env: Box::leak(Box::new(move |name: &str| {
                env_text(ports.vars.get(name).map(OsStr::to_os_string))
            })),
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
