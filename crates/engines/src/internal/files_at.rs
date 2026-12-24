use crate::is_regular_file::is_regular_file;
use crate::listed_at::listed_at;
use crate::types::Stop;
use crate::EnginePorts;
use rules::RelPath;
use std::path::Path;

pub(crate) fn files_at(top: &Path, folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<RelPath>, Stop> {
    let mut files = listed_at(top, folder, ports)?;
    files.retain(|path| is_regular_file(top, &folder.join(path.as_str()), ports.files));
    Ok(files)
}
