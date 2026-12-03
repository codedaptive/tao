//! `Counts::of`: the counts of a report's lists.

use super::ListLengths;
use crate::Counts;
use rules::{Finding, Kind, Severity};

impl Counts {
    /// Counts the kept `findings` (all, by severity, by kind) and carries each of `lengths` to its count of the same
    /// name.
    pub(crate) fn of(findings: &[Finding], lengths: ListLengths) -> Counts {
        let count = |keep: fn(&Finding) -> bool| findings.iter().filter(|f| keep(f)).count();
        Counts {
            findings: findings.len(),
            errors: count(|f| f.severity == Severity::Error),
            warnings: count(|f| f.severity == Severity::Warning),
            quality: count(|f| f.kind == Kind::Quality),
            security: count(|f| f.kind == Kind::Security),
            silenced: lengths.silenced,
            not_available: lengths.not_available,
            failed: lengths.failed,
            not_applicable: lengths.not_applicable,
            covers_nothing: lengths.covers_nothing,
            expired: lengths.expired,
            unverified: lengths.unverified,
        }
    }
}
