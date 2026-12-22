use crate::EnginePorts;

use super::ignored_entries;
use crate::git_stop::git_stop;
use crate::repo_top_or_none::repo_top_or_none;
use crate::types::Stop;
use std::path::{Path, PathBuf};

pub(crate) fn ignored_python(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<(PathBuf, bool)>, Stop> {
    let Some(top) = repo_top_or_none(folder, ports)? else { return Ok(Vec::new()) };
    let listed = ports.repo.ignored_folders(&top).map_err(|err| git_stop(err, ports))?;
    let mut entries = ignored_entries(&listed, &top, folder);
    entries.retain(|(path, is_folder)| !is_folder || holds_python(path, ports.files));
    Ok(entries)
}

fn holds_python(dir: &Path, files: &dyn ports::Files) -> bool {
    let Ok(entries) = files.list(dir) else { return false };
    entries.into_iter().any(|child| match child.kind {
        ports::FileKind::Folder => holds_python(&dir.join(child.name), files),
        ports::FileKind::File => child.name.as_encoded_bytes().ends_with(b".py"),
        _ => false,
    })
}
