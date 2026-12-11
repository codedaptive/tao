//! `RuffSettingsFound`: the project's ruff settings file the import's search found, as read.

use std::path::PathBuf;

/// The file the search found, its text, and ruff's table in it: the whole file for `.ruff.toml` and `ruff.toml`,
/// the `tool.ruff` table for a `pyproject.toml` (`pyproject` true).
#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RuffSettingsFound {
    pub(crate) file: PathBuf,
    pub(crate) pyproject: bool,
    pub(crate) text: String,
    pub(crate) settings: toml::Table,
    /// How many folders above the searched folder (the rule file's) the file sits; 0 for that folder itself.
    pub(crate) up: usize,
    /// The other ruff settings files in the file's folder, absolute, in the search's order: ruff reads only the
    /// first, so the import leaves these in place and names them.
    pub(crate) not_read: Vec<PathBuf>,
}
