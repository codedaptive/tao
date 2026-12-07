//! `narrow_paths`: the paths an engine that narrows is given on its command line.

use crate::kept_by::kept_by;
use rules::{Engine, RelPath};
use std::path::Path;

/// The entries of `only` (relative to `folder`, the rule file's folder) that `engine` is given, in their order: a
/// folder on disk (`folder.join(entry).is_dir()`) is kept, and a file when `kept_by(engine)` keeps it, so an engine
/// is never named a file of a type it does not check.
pub(crate) fn narrow_paths(engine: Engine, folder: &Path, only: &[RelPath]) -> Vec<RelPath> {
    let keep = kept_by(engine);
    only.iter()
        .filter(|entry| folder.join(entry.as_str()).is_dir() || keep(Path::new(entry.as_str())))
        .cloned()
        .collect()
}
