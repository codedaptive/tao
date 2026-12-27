use crate::asked_once::asked_once;
use crate::source_files::source_files;
use crate::types::Stop;
use crate::EnginePorts;
use std::path::{Component, Path, PathBuf};

pub(crate) fn ast_grep_source_files(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    asked_once(&ports.memo.walked, folder, || {
        let mut files = source_files(folder, |_| true, ports)?;
        files.retain(|path| !has_dot_name(path));
        Ok(files)
    })
}

fn has_dot_name(path: &Path) -> bool {
    path.components()
        .any(|part| matches!(part, Component::Normal(name) if name.as_encoded_bytes().starts_with(b".")))
}
