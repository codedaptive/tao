use crate::EnginePorts;

use super::shell_files_with;
use crate::is_regular_file::is_regular_file;
use crate::listed_at::listed_at;
use crate::repo_top::repo_top;
use crate::types::Stop;
use std::path::{Path, PathBuf};

const HEAD_BYTES: u64 = 257;

pub(crate) fn shell_files(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let top = repo_top(folder, ports)?;
    let listed: Vec<PathBuf> = listed_at(&top, folder, ports)?.iter().map(|path| PathBuf::from(path.as_str())).collect();
    Ok(shell_files_with(folder, folder, &listed, &|full: &Path| is_regular_file(&top, full, ports.files), &|path| ports.files.read_head(path, HEAD_BYTES)))
}
