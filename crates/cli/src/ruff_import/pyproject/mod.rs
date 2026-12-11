//! pyproject.toml's `[tool.ruff]` and `[tool.ruff.*]` tables cut out byte for byte, and put back.

mod cut_piece;
mod cut_piece_from_json;
mod cut_piece_to_json;
mod cut_ruff_tables;
mod header_line;
mod header_lines;
mod put_back;
mod put_back_ruff_tables;
mod ruff_cut;

pub(crate) use cut_piece::CutPiece;
pub(crate) use cut_ruff_tables::cut_ruff_tables;
pub(crate) use put_back_ruff_tables::put_back_ruff_tables;
pub(crate) use ruff_cut::RuffCut;

#[cfg(test)]
mod cut_piece_from_json_tests;
#[cfg(test)]
mod cut_piece_to_json_tests;
#[cfg(test)]
mod cut_ruff_tables_tests;
#[cfg(test)]
mod header_lines_tests;
#[cfg(test)]
mod put_back_ruff_tables_tests;
