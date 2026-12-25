use crate::EnginePorts;

use crate::is_regular_file::is_regular_file;
use crate::listed_at::listed_at;
use crate::repo_top::repo_top;
use crate::types::Stop;
use std::path::{Path, PathBuf};

pub(crate) fn source_files(folder: &Path, keep: fn(&Path) -> bool, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let top = repo_top(folder, ports)?;
    Ok(listed_at(&top, folder, ports)?
        .into_iter()
        .map(|path| PathBuf::from(path.as_str()))
        .filter(|path| keep(path))
        .filter(|path| is_regular_file(&top, &folder.join(path), ports.files))
        .collect())
}
