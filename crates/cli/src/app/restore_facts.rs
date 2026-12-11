//! `RestoreFacts`: what the disk shows of an import's files, for `check_restore` to judge.
//! Data only; check_restore_tests.rs covers it.

/// What `restore_facts_of` found for one import record. The pyproject fields are looked at only for a cut, whose
/// settings file is pyproject.toml; for a rename they stay `None` and `Ok(None)`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RestoreFacts {
    /// Something is at the record's `.old` path (`renamed` or `cut_to`), a symbolic link included.
    pub(crate) old_there: bool,
    /// Something is at the record's settings path, a symbolic link included.
    pub(crate) settings_there: bool,
    /// The paths of the entries at `.ruff.toml` and at `ruff.toml` in the settings file's folder that are
    /// regular files, a symbolic link to one included (a folder or a dangling link is not), in ruff's order
    /// (`.ruff.toml` first).
    pub(crate) ruff_files_there: Vec<String>,
    /// For a cut, why pyproject.toml is not to be written through (`regular_file_refusal`'s text).
    pub(crate) pyproject_not_file: Option<String>,
    /// For a cut, pyproject.toml's text; `Ok(None)` when nothing is there, and `Ok(None)`, unread, when
    /// `pyproject_not_file` holds; `Err` with why it could not be read.
    pub(crate) pyproject: Result<Option<String>, String>,
}
