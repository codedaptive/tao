//! `ImportRecord`: one `cctao import ruff`, as its line in `imports.jsonl` keeps it (SPEC-engine-settings, 2).

use super::WrittenFile;
use crate::ruff_import::pyproject::CutPiece;

/// What one import moved and wrote, so a restore can put the project's ruff settings back. Every path is absolute.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ImportRecord {
    /// When the import ran, UTC RFC 3339 (`utc_rfc3339`); with `folder`, what a restore line names to close it.
    pub(crate) time: String,
    /// The repository's top.
    pub(crate) folder: String,
    /// The rule file the import wrote into.
    pub(crate) rules: String,
    /// The project's ruff settings file the import read.
    pub(crate) settings: String,
    /// The `.old` path `ruff.toml` or `.ruff.toml` was renamed to; None when nothing was renamed.
    pub(crate) renamed: Option<String>,
    /// `pyproject.toml.ruff.old` when ruff tables were cut from `pyproject.toml`; None when nothing was cut.
    pub(crate) cut_to: Option<String>,
    /// The cut tables' bytes and where they sat; empty when nothing was cut.
    pub(crate) cut: Vec<CutPiece>,
    /// Each file the import wrote, with its hash.
    pub(crate) written: Vec<WrittenFile>,
}
