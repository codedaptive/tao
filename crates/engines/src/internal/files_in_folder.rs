use crate::files_at::files_at;
use crate::repo_top_or_none::repo_top_or_none;
use crate::types::Stop;
use crate::EnginePorts;
use rules::RelPath;
use std::path::Path;

pub(crate) fn files_in_folder(folder: &Path, ports: EnginePorts<'_>) -> Result<Option<Vec<RelPath>>, Stop> {
    let Some(top) = repo_top_or_none(folder, ports)? else { return Ok(None) };
    files_at(&top, folder, ports).map(Some)
}
