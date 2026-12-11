//! `RestoreRefusal`: why a restore of an import did not run, and what to do.

/// What stopped the restore (`what`), naming the file, and the step that clears it (`fix`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RestoreRefusal {
    pub(crate) what: String,
    pub(crate) fix: String,
}
