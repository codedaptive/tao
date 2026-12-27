use super::{assemble_report_checked, watch_ids, ReportDay};
use crate::base::{added_since, fold_added_files, fold_untracked, keep_added, top_and_folder, uncertain_without_added};
use crate::{out_of_play, ApprovalCheck, BaseMode, Oid, Report, ReportError, ReportPorts};
use rules::{RuleFile, RuleOutcome};
use std::path::Path;

pub fn build_report_with_no_files_checked(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: Option<(&Path, &Oid)>,
    no_files: Vec<(String, String)>,
    check: &ApprovalCheck,
    ports: &ReportPorts,
) -> Result<Report, ReportError> {
    let today = ReportDay::at(ports.clock.wall_secs());
    let Some((dir, oid)) = base else {
        return Ok(assemble_report_checked(rules, outcomes, None, today, &no_files, |findings| findings, check));
    };
    let (top, folder) = top_and_folder(rules, dir, ports.repo, ports.files)?;
    let revision = ports::Oid(oid.as_str().to_string());
    let (mut lines, changes) = added_since(ports.repo, &top, &revision)?;
    let mut left_out = watch_ids(rules);
    left_out.extend(out_of_play(rules, false, &no_files).2);
    let findings = outcomes.iter().flat_map(|(_, outcome)| match outcome {
        RuleOutcome::Findings(found) => found.as_slice(),
        _ => &[],
    });
    let uncertain = uncertain_without_added(findings, &changes, &lines, &folder, &left_out);
    let under = fold_untracked(&mut lines, ports.repo.untracked_entries(&top).map_err(ReportError::Vcs)?);
    fold_added_files(&mut lines, changes);
    let keep_new = |findings| keep_added(findings, &lines, &under, &folder);
    let report = assemble_report_checked(rules, outcomes, Some(oid.clone()), today, &no_files, keep_new, check);
    Ok(Report { base_mode: Some(BaseMode::AddedLines), ..report }.with_uncertain(uncertain))
}
