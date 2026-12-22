use crate::files_in_folder::files_in_folder;
use crate::repo_top::repo_top;
use crate::types::Stop;
use crate::EnginePorts;
use rules::RelPath;
use std::path::Path;

pub(crate) fn line_refs_listed(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<RelPath>, Stop> {
    let Some(mut files) = files_in_folder(folder, ports)? else {
        repo_top(folder, ports)?;
        return Err(Stop::Failed { code: None, stderr: "git listing unavailable".into() });
    };
    files.sort();
    Ok(files)
}
