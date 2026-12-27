use super::ListLengths;
use crate::Counts;
use rules::{Finding, Kind, Severity};

impl Counts {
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
            skipped: 0,
            not_applicable: lengths.not_applicable,
            covers_nothing: lengths.covers_nothing,
            expired: lengths.expired,
            unverified: lengths.unverified,
            uncertain: 0,
        }
    }
}
