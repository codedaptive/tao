use crate::files_at::files_at;
use crate::repo_top::repo_top;
use crate::types::Stop;
use crate::EnginePorts;
use rules::RelPath;
use std::path::Path;

pub(crate) fn line_refs_listed(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<RelPath>, Stop> {
    let top = repo_top(folder, ports)?;
    let mut files = files_at(&top, folder, ports)?;
    files.sort();
    Ok(files)
}
