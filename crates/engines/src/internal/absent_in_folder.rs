use crate::git_listing::tracked_listed;
use crate::rel_to_folder::rel_to_folder;
use crate::repo_top_or_none::repo_top_or_none;
use crate::{EnginePorts, types::Stop};
use ports::WorkTreeState;
use rules::RelPath;
use std::path::Path;

pub(crate) fn absent_in_folder(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<(RelPath, WorkTreeState)>, Stop> {
    let Some(top) = repo_top_or_none(folder, ports)? else { return Ok(Vec::new()) };
    Ok(tracked_listed(&top, ports)?.into_iter()
        .filter(|entry| entry.state != WorkTreeState::CheckedOut)
        .filter(|entry| !entry.path.as_os_str().as_encoded_bytes().ends_with(b"/"))
        .filter_map(|entry| rel_to_folder(&top, folder, &entry.path.to_string_lossy()).map(|path| (path, entry.state)))
        .collect())
}
