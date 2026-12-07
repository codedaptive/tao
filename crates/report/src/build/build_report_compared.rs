//! `build_report_compared`: the report of a check against a base commit, by the comparison.
//! No sibling unit test: it is git, clock and file-system wiring, covered by the zone integration test `tests/compare.rs`.

use crate::{build_report_compared_checked, ApprovalCheck, Oid, Report, ReportError};
use rules::{Finding, RuleFile, RuleOutcome};
use std::path::Path;

/// The report with no approvals checked, as `build_report_compared_checked` gives it with `ApprovalCheck::default()`:
/// its `approvals` `by` is null and not checked, and `unverified` is empty.
pub fn build_report_compared(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: (&Path, &Oid),
    base_findings: Vec<Finding>,
    no_files: Vec<(String, String)>,
) -> Result<Report, ReportError> {
    build_report_compared_checked(rules, outcomes, base, base_findings, no_files, &ApprovalCheck::default())
}
