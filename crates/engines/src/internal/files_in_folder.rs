use crate::EnginePorts;
use crate::is_regular_file::is_regular_file;
use crate::listed_in_folder::listed_in_folder;
use crate::types::Stop;
use rules::RelPath;
use std::path::Path;

pub(crate) fn files_in_folder(folder: &Path, ports: EnginePorts<'_>) -> Result<Option<Vec<RelPath>>, Stop> {
    let Some((top, mut files)) = listed_in_folder(folder, ports)? else { return Ok(None) };
    files.retain(|path| is_regular_file(&top, &folder.join(path.as_str()), ports.files));
    Ok(Some(files))
}
