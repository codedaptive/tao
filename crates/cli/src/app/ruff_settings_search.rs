//! `ruff_settings_search`: the search for the project's ruff settings file (SPEC-engine-settings, "The project's
//! ruff settings"), shared by the import (`find_ruff_settings`) and `--loosened` (`ruff_settings_loosenings`); `NAMES`
//! is also read by the restore checks (`check_restore`, `restore_facts_of`).

use std::path::{Component, Path, PathBuf};
use toml::{Table, Value};

/// ruff's settings file names in the order the search tries them in one folder.
pub(crate) const NAMES: [&str; 3] = [".ruff.toml", "ruff.toml", "pyproject.toml"];

/// The first ruff settings file from `folder`, relative to the repository's top (empty or `.` at the top), up to
/// and including the top, never above it: in each folder `.ruff.toml`, `ruff.toml`, then `pyproject.toml` only when
/// it holds a `tool.ruff` table. `read` gives the bytes of a path relative to the top, None when it is absent; the
/// files are reached only through it, and its Err ends the search.
///
/// Some((file, up, bytes)): the file's path relative to the top, how many folders above `folder` it sits (0 for
/// `folder` itself), and its bytes. A `pyproject.toml` that is not UTF-8 TOML stops the search too, given the same
/// way, since whether it holds ruff settings cannot be told: each caller handles a file that does not parse. None
/// when no folder holds one.
pub(crate) fn ruff_settings_search<E>(
    folder: &Path,
    read: &dyn Fn(&Path) -> Result<Option<Vec<u8>>, E>,
) -> Result<Option<(PathBuf, usize, Vec<u8>)>, E> {
    let parts: Vec<Component> = folder.components().filter(|part| *part != Component::CurDir).collect();
    for up in 0..=parts.len() {
        let dir: PathBuf = parts[..parts.len() - up].iter().collect();
        for name in NAMES {
            let file = dir.join(name);
            let Some(bytes) = read(&file)? else { continue };
            if name != "pyproject.toml" || ruff_table_or_unreadable(&bytes) {
                return Ok(Some((file, up, bytes)));
            }
        }
    }
    Ok(None)
}

/// Whether a `pyproject.toml`'s bytes hold a `tool.ruff` table, or do not read as UTF-8 TOML.
fn ruff_table_or_unreadable(bytes: &[u8]) -> bool {
    let Some(table) = std::str::from_utf8(bytes).ok().and_then(|text| text.parse::<Table>().ok()) else {
        return true;
    };
    matches!(table.get("tool").and_then(|tool| tool.get("ruff")), Some(Value::Table(_)))
}
