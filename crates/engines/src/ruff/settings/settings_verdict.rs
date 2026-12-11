//! `SettingsVerdict`: what ruff itself says of a project's ruff settings file.

/// Ruff's verdict on one settings file (SPEC-engine-settings 2, "settings ruff itself rejects").
/// `Accepted`: ruff reads the file (it exits 0, proof v1). `Rejected(why)`: ruff refused it, `why` ruff's own words
/// (exit 2 with `ruff failed` and the cause on stderr, proof v2). `NotRun(why)`: ruff could not be run (not on PATH,
/// could not start, timed out), so there is no verdict; `why` says what stopped it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SettingsVerdict {
    Accepted,
    Rejected(String),
    NotRun(String),
}
