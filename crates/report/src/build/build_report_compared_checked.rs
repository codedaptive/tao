//! `build_report_compared_checked`: the report of a check against a base commit, by the comparison, given approvals.
//! No sibling unit test: it is git, clock and file-system wiring, covered by the zone integration test `tests/compare.rs`.

use super::{assemble_report_checked, ReportDay};
use crate::base::top_and_folder;
use crate::exceptions::today;
use crate::{keep_caused, ApprovalCheck, BaseMode, Oid, Report, ReportError};
use rules::{Finding, RuleFile, RuleOutcome};
use std::path::Path;

/// The report of `outcomes` under `rules` against `base`, `(repository, resolved base id)`, in the comparison mode, so
/// `base_mode` is `BaseMode::Compare`: only the findings the change since the base caused are new, judged against
/// `base_findings` (see `keep_caused` for the comparison). `base_findings` are the base run's findings of the rules
/// cli ran there; a base run that failed or was not available is cli's to hand in as a Failed outcome in `outcomes`.
/// The exceptions, `date`, `expired`, `exceptions_in_force`, `no_files`, `unverified` and `approvals` are as
/// `build_report_with_no_files_checked` gives them with a base and `check`. ccvcslib is asked at the repository top as
/// git gave it, and finding paths are relative to the rule file's folder, taken relative to the top (see
/// `top_and_folder`). A failed ccvcslib question is `ReportError::Vcs`; a folder or top that cannot be canonicalized,
/// or a folder outside the repository, is `ReportError::Folder`.
///
/// The report's `record` holds the telemetry record's rules (see `rules_record`), from the same outcomes, its findings
/// those the comparison kept. A watch rule's outcomes reach only `record` (see `assemble_report_checked`).
///
/// `check` is cli's approval check (see `ApprovalCheck`): an exception it found not verified silences nothing and is
/// listed in `unverified`, and `approvals` carries its `by` and `checked`.
pub fn build_report_compared_checked(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: (&Path, &Oid),
    base_findings: Vec<Finding>,
    no_files: Vec<(String, String)>,
    check: &ApprovalCheck,
) -> Result<Report, ReportError> {
    let (day, date) = today();
    let (repo, oid) = base;
    let (top, folder) = top_and_folder(rules, repo)?;
    let mut failure = None;
    let keep_new = |findings| {
        keep_caused(findings, &base_findings, rules, &top, oid, &folder).unwrap_or_else(|err| {
            failure = Some(err);
            Vec::new()
        })
    };
    let today = ReportDay { day, date };
    let report = assemble_report_checked(rules, outcomes, Some(oid.clone()), today, &no_files, keep_new, check);
    match failure {
        Some(err) => Err(err),
        None => Ok(Report { base_mode: Some(BaseMode::Compare), ..report }),
    }
}
