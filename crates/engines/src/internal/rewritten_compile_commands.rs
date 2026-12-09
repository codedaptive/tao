//! `rewritten_compile_commands`: a `compile_commands.json` with its paths under the head's top named under the copy's.

use crate::command_words::command_words;
use crate::moved_args::moved_args;
use crate::moved_path::moved_path;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

/// `bytes`, a JSON compilation database in the head folder `folder`, with each entry's paths under a `heads` form
/// named under `copy_top`. Relative paths in an entry are taken from the folder the head's build ran in: its
/// `directory` (itself taken from `folder` when relative). `directory`, `file` and `output` go through `moved_path`;
/// `arguments` through `moved_args` (slash flags read when `windows`), or, when an entry has only a `command`, that
/// command split by `command_words` (MSVC rules when `windows`) and written back as `arguments`. Either way `command`
/// is removed: clang reads `arguments` before `command` (clang-tidy 23.1.6, Homebrew LLVM, reads `arguments` when an
/// entry holds both), so an entry holding both would otherwise keep an unrewritten `command` naming the head, and a
/// list needs no quoting. Every other key is kept. Parsed as JSON and written back pretty-printed;
/// Err names what is wrong when the text is not JSON or not an array of objects with string paths.
pub(crate) fn rewritten_compile_commands(
    bytes: &[u8],
    folder: &Path,
    heads: &[PathBuf],
    copy_top: &Path,
    windows: bool,
) -> Result<Vec<u8>, String> {
    let mut database: Value = serde_json::from_slice(bytes).map_err(|error| error.to_string())?;
    let entries = database.as_array_mut().ok_or_else(|| "not a JSON array".to_string())?;
    for (n, entry) in entries.iter_mut().enumerate() {
        let entry = entry.as_object_mut().ok_or_else(|| format!("entry {n} is not an object"))?;
        rewrite_entry(entry, n, folder, heads, copy_top, windows)?;
    }
    serde_json::to_vec_pretty(&database).map_err(|error| error.to_string())
}

/// One entry of the database, rewritten in place as `rewritten_compile_commands` says.
fn rewrite_entry(
    entry: &mut Map<String, Value>,
    n: usize,
    folder: &Path,
    heads: &[PathBuf],
    copy_top: &Path,
    windows: bool,
) -> Result<(), String> {
    let directory = text(entry, "directory", n)?;
    let ran_in = folder.join(directory.as_deref().unwrap_or_default());
    let file = text(entry, "file", n)?;
    let output = text(entry, "output", n)?;
    let paths = [("directory", directory, folder), ("file", file.clone(), &ran_in), ("output", output, &ran_in)];
    for (key, path, from) in paths {
        if let Some(moved) = path.and_then(|path| moved_path(&path, from, heads, copy_top)) {
            entry.insert(key.to_string(), moved.to_string_lossy().into());
        }
    }
    let args = match (entry.get("arguments"), text(entry, "command", n)?) {
        (Some(arguments), _) => {
            let args = strings(arguments).ok_or_else(|| format!("entry {n}: arguments is not a list of strings"))?;
            entry.remove("command");
            args
        }
        (None, Some(command)) => {
            entry.remove("command");
            command_words(&command, windows)
        }
        (None, None) => return Ok(()),
    };
    entry.insert("arguments".to_string(), moved_args(&args, &ran_in, heads, copy_top, file.as_deref(), windows).into());
    Ok(())
}

/// The string at `key` in `entry`, None when the key is absent; Err when it holds anything but a string.
fn text(entry: &Map<String, Value>, key: &str, n: usize) -> Result<Option<String>, String> {
    entry
        .get(key)
        .map(|value| value.as_str().map(str::to_string).ok_or_else(|| format!("entry {n}: {key} is not a string")))
        .transpose()
}

/// `value` as a list of strings; None when it is not an array or holds anything but strings.
fn strings(value: &Value) -> Option<Vec<String>> {
    value.as_array()?.iter().map(|item| item.as_str().map(str::to_string)).collect()
}
