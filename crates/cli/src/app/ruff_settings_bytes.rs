//! `ruff_settings_bytes`: what counts of a candidate for the project's ruff settings (SPEC-engine-settings, The
//! project's ruff settings).

use crate::ruff_import::pyproject::cut_ruff_tables;
use std::path::Path;

/// The bytes of the file at `name` (a path whose last part is the file's name) that count as ruff settings, from
/// `bytes`, its content (None when it is missing). A `pyproject.toml` counts only its `[tool.ruff]` tables: the cut
/// pieces' bytes joined in their order, None when it holds no `tool.ruff`; when the text is not UTF-8 or the cut
/// fails, the whole file counts, so a change to it is never missed. Any other file counts whole.
pub(crate) fn ruff_settings_bytes(name: &str, bytes: Option<Vec<u8>>) -> Option<Vec<u8>> {
    let bytes = bytes?;
    if Path::new(name).file_name().is_none_or(|file| file != "pyproject.toml") {
        return Some(bytes);
    }
    let Ok(text) = std::str::from_utf8(&bytes) else { return Some(bytes) };
    match cut_ruff_tables(text) {
        Ok(cut) => cut.map(|cut| cut.pieces.iter().flat_map(|piece| piece.bytes.bytes()).collect()),
        Err(_) => Some(bytes),
    }
}
