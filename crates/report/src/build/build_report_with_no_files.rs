//! `build_report_with_no_files`: the report of a check whose engines flagged rules that had no file to check.
//! No sibling unit test: it is git, clock and file-system wiring, covered by the ZITs `tests/new_only.rs` and
//! `tests/no_base.rs`.

use crate::{build_report_with_no_files_checked, ApprovalCheck, Oid, Report, ReportError};
use rules::{RuleFile, RuleOutcome};
use std::path::Path;

/// The report with no approvals checked, as `build_report_with_no_files_checked` gives it with
/// `ApprovalCheck::default()`: its `approvals` `by` is null and not checked, and `unverified` is empty.
pub fn build_report_with_no_files(
    rules: &RuleFile,
    outcomes: Vec<(String, RuleOutcome)>,
    base: Option<(&Path, &Oid)>,
    no_files: Vec<(String, String)>,
) -> Result<Report, ReportError> {
    build_report_with_no_files_checked(rules, outcomes, base, no_files, &ApprovalCheck::default())
}
