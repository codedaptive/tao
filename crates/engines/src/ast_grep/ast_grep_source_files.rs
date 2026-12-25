use crate::source_files::source_files;
use crate::types::Stop;
use crate::EnginePorts;
use std::path::{Component, Path, PathBuf};

pub(crate) fn ast_grep_source_files(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let listed = || ports.memo.listed.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
    if let Some(files) = listed().as_ref().and_then(|lists| lists.get(folder)) {
        return Ok(files.clone());
    }
    let mut files = source_files(folder, |_| true, ports)?;
    files.retain(|path| !has_dot_name(path));
    if let Some(lists) = listed().as_mut() {
        lists.insert(folder.to_path_buf(), files.clone());
    }
    Ok(files)
}

fn has_dot_name(path: &Path) -> bool {
    path.components()
        .any(|part| matches!(part, Component::Normal(name) if name.as_encoded_bytes().starts_with(b".")))
}
