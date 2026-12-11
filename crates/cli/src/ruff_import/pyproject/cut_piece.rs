//! One run of `[tool.ruff]` tables cut from pyproject.toml, as the import record keeps it.

/// The cut text and where it sat. Adjacent ruff tables make one piece; ruff tables with another table between them
/// make separate pieces.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct CutPiece {
    /// The byte where the piece began in the original text.
    pub(crate) offset: usize,
    /// The cut text, byte for byte.
    pub(crate) bytes: String,
    /// The trimmed header line of the table before the piece in the original; None when only top-level keys, or
    /// nothing, came before it.
    pub(crate) after: Option<String>,
}
