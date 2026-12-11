//! `ruff_settings_file_in`: the ruff settings file ruff uses for a folder, read through a given reader.

use crate::ruff::ruff_table;
use std::path::{Path, PathBuf};

/// ruff's settings file names in the order it looks at them within one folder.
const NAMES: [&str; 3] = [".ruff.toml", "ruff.toml", "pyproject.toml"];

/// The settings file ruff uses for `folder` (SPEC-engine-settings 2, "Which file"): from `folder` upward to `top`
/// inclusive, nearest folder first; in each, `.ruff.toml`, then `ruff.toml`, then `pyproject.toml`, the first found
/// being the one (proof-log-which w1-w6, ruff 0.17.4). `read(path)` is Some(text) for a file that exists and reads.
/// `.ruff.toml` and `ruff.toml` count whenever they read, an empty one too (proof w1); `pyproject.toml` counts only
/// when it holds a ruff table (`ruff_table`). A `folder` not under `top` is the only folder looked in, so nothing
/// above the checked tree is read. None when nothing is found.
pub(crate) fn ruff_settings_file_in(folder: &Path, top: &Path, read: &dyn Fn(&Path) -> Option<String>) -> Option<PathBuf> {
    let under = folder.starts_with(top);
    for dir in folder.ancestors() {
        let found = NAMES.iter().map(|name| dir.join(name)).find(|path| {
            read(path).is_some_and(|text| !path.ends_with("pyproject.toml") || matches!(ruff_table(&text, true), Ok(Some(_))))
        });
        if found.is_some() || !under || dir == top {
            return found;
        }
    }
    None
}
