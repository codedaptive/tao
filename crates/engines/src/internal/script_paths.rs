use crate::shellcheck::shell_files;
use crate::types::Stop;
use crate::EnginePorts;
use rules::RelPath;
use std::path::Path;

pub(crate) fn script_paths(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<RelPath>, Stop> {
    let paths = shell_files(folder, ports)?;
    Ok(paths.iter().map(|path| RelPath::new(&path.to_string_lossy())).collect())
}
