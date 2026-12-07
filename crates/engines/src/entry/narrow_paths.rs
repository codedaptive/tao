//! `narrow_paths`: the paths an engine that narrows is given on its command line.

use crate::kept_by::kept_by;
use crate::ruff::ruff_folders;
use rules::{Engine, RelPath};
use std::path::Path;

/// The entries of `only` (relative to `folder`, the rule file's folder) that `engine` is given, in their order: a
/// folder on disk (`folder.join(entry).is_dir()`) is kept, and a file when `kept_by(engine)` keeps it, so an engine
/// is never named a file of a type it does not check. Ruff is given the folders that hold the kept entries
/// (`ruff_folders`) instead, so its config's `include` applies as in the whole run.
pub(crate) fn narrow_paths(engine: Engine, folder: &Path, only: &[RelPath]) -> Vec<RelPath> {
    let keep = kept_by(engine);
    let kept = only
        .iter()
        .filter(|entry| folder.join(entry.as_str()).is_dir() || keep(Path::new(entry.as_str())))
        .cloned()
        .collect();
    match engine {
        Engine::Ruff => ruff_folders(kept, |entry| folder.join(entry.as_str()).is_dir()),
        _ => kept,
    }
}
