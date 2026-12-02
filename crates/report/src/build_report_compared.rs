//! `build_report_compared`: the report of a check against a base commit, by the comparison.

use crate::{assemble_report, keep_caused, today, top_and_folder, BaseMode, Oid, Report, ReportError};
use rules::{Finding, RuleFile, RuleOutcome};
use std::path::Path;

/// The report of `outcomes` under `rules` against `base`, `(repository, resolved base id)`, in the comparison mode, so
/// `base_mode` is `BaseMode::Compare`: only the findings the change since the base caused are new, judged against
/// `base_findings` (see `keep_caused` for the comparison). `base_findings` are the base run's findings of the rules
/// cli ran there; a base run that failed or was not available is cli's to hand in as a Failed outcome in `outcomes`.
/// The exceptions, `date`, `expired`, `exceptions_in_force` and `no_files` are as `build_report_with_no_files` gives
/// them with a base. ccvcslib is asked at the repository top as git gave it, and finding paths are relative to the
/// rule file's folder, taken relative to the top (see `top_and_folder`). A failed ccvcslib question is
/// `ReportError::Vcs`; a folder or top that cannot be canonicalized, or a folder outside the repository, is
/// `ReportError::Folder`.
///
/// The report's `record` holds the telemetry record's rules (see `rules_record`), from the same outcomes, its findings
/// those the comparison kept. A watch rule's outcomes reach only `record` (see `assemble_report`).
pub fn build_report_compared(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: (&Path, &Oid),
    base_findings: Vec<Finding>,
    no_files: Vec<(String, String)>,
) -> Result<Report, ReportError> {
    let (day, date) = today();
    let (repo, oid) = base;
    let (top, folder) = top_and_folder(rules, repo)?;
    let mut failure = None;
    let report = assemble_report(rules, outcomes, Some(oid.clone()), day, date, &no_files, |findings| {
        keep_caused(findings, &base_findings, rules, &top, oid, &folder).unwrap_or_else(|err| {
            failure = Some(err);
            Vec::new()
        })
    });
    match failure {
        Some(err) => Err(err),
        None => Ok(Report { base_mode: Some(BaseMode::Compare), ..report }),
    }
}
