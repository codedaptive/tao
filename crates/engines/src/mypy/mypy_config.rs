//! `mypy_config`: the config file mypy itself would read when run in a folder, found through a read probe.

use std::path::{Path, PathBuf};
use toml::{Table, Value};

/// mypy's config file names in the order it tries them in one directory, each with what makes the file count.
const CANDIDATES: [(&str, fn(&str) -> bool); 4] =
    [("mypy.ini", any), (".mypy.ini", any), ("pyproject.toml", has_tool_mypy), ("setup.cfg", has_mypy_section)];

pub(crate) fn mypy_config(
    folder: &Path,
    top: &Path,
    read: &dyn Fn(&Path) -> Result<Option<String>, String>,
) -> Result<Option<PathBuf>, String> {
    let dirs: Vec<&Path> = if folder.starts_with(top) {
        folder.ancestors().take_while(|dir| dir.starts_with(top)).collect()
    } else {
        vec![folder]
    };
    for dir in dirs {
        for (name, counts) in CANDIDATES {
            let path = dir.join(name);
            if read(&path)?.is_some_and(|text| counts(&text)) {
                return Ok(Some(path));
            }
        }
    }
    Ok(None)
}

/// Any contents count.
fn any(_: &str) -> bool {
    true
}

/// Whether `text` parses as TOML with a `tool.mypy` table.
fn has_tool_mypy(text: &str) -> bool {
    text.parse::<Table>()
        .is_ok_and(|table| table.get("tool").and_then(|tool| tool.get("mypy")).is_some_and(Value::is_table))
}

/// Whether some line of `text`, trimmed, is exactly `[mypy]`.
fn has_mypy_section(text: &str) -> bool {
    text.lines().any(|line| line.trim() == "[mypy]")
}
