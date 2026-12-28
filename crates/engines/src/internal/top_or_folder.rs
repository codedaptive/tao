use crate::repo_top::repo_top;
use crate::resolved_top::resolved_top;
use crate::EnginePorts;
use std::path::{Path, PathBuf};

pub(crate) fn top_or_folder(folder: &Path, ports: EnginePorts<'_>) -> PathBuf {
    repo_top(folder, ports)
        .and_then(|top| resolved_top(&top, ports.files))
        .unwrap_or_else(|_| folder.to_path_buf())
}
