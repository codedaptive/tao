use crate::shellcheck::shell_files;
use crate::EnginePorts;
use rules::RelPath;
use std::path::Path;

pub(crate) fn script_paths(folder: &Path, ports: EnginePorts<'_>) -> Option<Vec<RelPath>> {
    let paths = shell_files(folder, ports).ok()?;
    Some(paths.iter().map(|path| RelPath::new(&path.to_string_lossy())).collect())
}
