//! What cutting the ruff tables from pyproject.toml gives.

use super::cut_piece::CutPiece;

/// pyproject.toml without its ruff tables, and the tables cut, in the order they sat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct RuffCut {
    /// The text with the pieces removed, every other byte as it was.
    pub(crate) kept: String,
    /// The cut pieces, by ascending offset.
    pub(crate) pieces: Vec<CutPiece>,
}
