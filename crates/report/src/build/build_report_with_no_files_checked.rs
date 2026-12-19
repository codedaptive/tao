use super::{assemble_report_checked, ReportDay};
use crate::base::{added_since, fold_added_files, fold_untracked, keep_added, top_and_folder};
use crate::{ApprovalCheck, BaseMode, Oid, Report, ReportError};
use ports::{Clock, Files, Repo};
use rules::{RuleFile, RuleOutcome};
use std::path::Path;

pub fn build_report_with_no_files_checked(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: Option<(&Path, &Oid)>,
    no_files: Vec<(String, String)>,
    check: &ApprovalCheck,
    repo: &dyn Repo,
    files: &dyn Files,
    clock: &dyn Clock,
) -> Result<Report, ReportError> {
    let today = ReportDay::at(clock.wall_secs());
    let Some((dir, oid)) = base else {
        return Ok(assemble_report_checked(rules, outcomes, None, today, &no_files, |findings| findings, check));
    };
    let (top, folder) = top_and_folder(rules, dir, repo, files)?;
    let revision = ports::Oid(oid.as_str().to_string());
    let (mut lines, changes) = added_since(repo, &top, &revision)?;
    let under = fold_untracked(&mut lines, repo.untracked_entries(&top).map_err(ReportError::Vcs)?);
    fold_added_files(&mut lines, changes);
    let keep_new = |findings| keep_added(findings, &lines, &under, &folder);
    let report = assemble_report_checked(rules, outcomes, Some(oid.clone()), today, &no_files, keep_new, check);
    Ok(Report { base_mode: Some(BaseMode::AddedLines), ..report })
}
