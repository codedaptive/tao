use crate::narrow_keep::narrow_keep;
use crate::ruff::ruff_folders;
use rules::{Engine, RelPath};
use std::path::Path;

pub(crate) fn narrow_paths(engine: Engine, folder: &Path, only: &[RelPath], files: &dyn ports::Files) -> Vec<RelPath> {
    let keep = narrow_keep(engine);
    let is_folder = |entry: &RelPath| {
        files.read_info(&folder.join(entry.as_str())).is_ok_and(|info| info.kind == ports::FileKind::Folder)
    };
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
