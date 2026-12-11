//! `Availability`: whether an engine can be run here.

/// Whether an engine can be run here: the programs its entry needs are found (ESLint's own may be the rule file's
/// folder's `node_modules/.bin/eslint`, the rest on PATH) and the version its probe reads is in one of its tested
/// lines or above the newest (untested), except Tessera, which is never available. `NotAvailable` is never "clean":
/// its `why` says what is missing, or which version is in no tested line and not above the newest, or could not be
/// read, and is the text a rule that needs the engine reports.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Availability {
    Available,
    NotAvailable { why: String },
}
