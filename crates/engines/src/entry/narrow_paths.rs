use crate::narrow_keep::narrow_keep;
use crate::ruff::ruff_folders;
use rules::{Engine, RelPath};
use std::path::Path;

pub(crate) fn narrow_paths(engine: Engine, folder: &Path, only: &[RelPath]) -> Vec<RelPath> {
    let keep = narrow_keep(engine);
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
