use crate::listed_at::listed_at;
use crate::repo_top_or_none::repo_top_or_none;
use crate::types::Stop;
use crate::EnginePorts;
use rules::RelPath;
use std::path::{Path, PathBuf};

pub(crate) fn listed_in_folder(folder: &Path, ports: EnginePorts<'_>) -> Result<Option<(PathBuf, Vec<RelPath>)>, Stop> {
    let Some(top) = repo_top_or_none(folder, ports)? else { return Ok(None) };
    let entries = listed_at(&top, folder, ports)?;
    Ok(Some((top, entries)))
}
