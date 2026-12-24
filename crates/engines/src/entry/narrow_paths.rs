use crate::is_folder_at::is_folder_at;
use crate::narrow_keep::narrow_keep;
use crate::ruff::ruff_folders;
use rules::{Engine, RelPath};
use std::path::Path;

pub(crate) fn narrow_paths(engine: Engine, folder: &Path, only: &[RelPath], files: &dyn ports::Files) -> Vec<RelPath> {
    let keep = narrow_keep(engine);
    let is_folder = |entry: &RelPath| is_folder_at(files, &folder.join(entry.as_str()));
    let kept = only
        .iter()
        .filter(|entry| is_folder(entry) || keep(Path::new(entry.as_str())))
        .cloned()
        .collect();
    match engine {
        Engine::Ruff => ruff_folders(kept, is_folder),
        _ => kept,
    }
}
