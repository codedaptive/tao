use super::{assemble_report_checked, ReportDay};
use crate::base::top_and_folder;
use crate::{keep_caused, ApprovalCheck, BaseMode, Oid, Report, ReportError};
use ports::{Clock, Files, Repo};
use rules::{Finding, RuleFile, RuleOutcome};
use std::path::Path;

pub fn build_report_compared_checked(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: (&Path, &Oid),
    base_findings: Vec<Finding>,
    no_files: Vec<(String, String)>,
    check: &ApprovalCheck,
    repo: &dyn Repo,
    files: &dyn Files,
    clock: &dyn Clock,
) -> Result<Report, ReportError> {
    let today = ReportDay::at(clock.wall_secs());
    let (repo_dir, oid) = base;
    let (top, folder) = top_and_folder(rules, repo_dir, repo, files)?;
    let mut failure = None;
    let keep_new = |findings| {
        keep_caused(findings, &base_findings, rules, &top, oid, &folder, repo, files).unwrap_or_else(|err| {
            failure = Some(err);
            Vec::new()
        })
    };
    let report = assemble_report_checked(rules, outcomes, Some(oid.clone()), today, &no_files, keep_new, check);
    match failure {
        Some(err) => Err(err),
        None => Ok(Report { base_mode: Some(BaseMode::Compare), ..report }),
    }
}
