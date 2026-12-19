use super::{assemble_report_checked, ReportDay};
use crate::base::{added_since, fold_added_files, fold_untracked, keep_added, top_and_folder};
use crate::exceptions::today;
use crate::{ApprovalCheck, BaseMode, Oid, Report, ReportError};
use ccvcslib::{GitVcs, Revision, Vcs};
use rules::{RuleFile, RuleOutcome};
use std::path::Path;

pub fn build_report_with_no_files_checked(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: Option<(&Path, &Oid)>,
    no_files: Vec<(String, String)>,
    check: &ApprovalCheck,
) -> Result<Report, ReportError> {
    let (day, date) = today();
    let today = ReportDay { day, date };
    let Some((repo, oid)) = base else {
        return Ok(assemble_report_checked(rules, outcomes, None, today, &no_files, |findings| findings, check));
    };
    let (top, folder) = top_and_folder(rules, repo)?;
    let vcs = GitVcs::default();
    let revision = Revision(oid.as_str().to_string());
    let (mut lines, changes) = added_since(&vcs, &top, &revision)?;
    let under = fold_untracked(&mut lines, vcs.untracked_entries(&top).map_err(ReportError::Vcs)?);
    fold_added_files(&mut lines, changes);
    let keep_new = |findings| keep_added(findings, &lines, &under, &folder);
    let report = assemble_report_checked(rules, outcomes, Some(oid.clone()), today, &no_files, keep_new, check);
    Ok(Report { base_mode: Some(BaseMode::AddedLines), ..report })
}
