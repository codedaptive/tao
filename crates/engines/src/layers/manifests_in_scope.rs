use crate::source_files::source_files;
use crate::types::Stop;
use rules::{RelPath, Rule};
use std::path::{Path, PathBuf};

pub(crate) fn manifests_in_scope(rule: &Rule, folder: &Path, keep: fn(&Path) -> bool, ports: crate::EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let mut manifests: Vec<PathBuf> = source_files(folder, keep, ports)?
        .into_iter()
        .filter(|path| rule.applies(&RelPath::new(&path.to_string_lossy())))
        .collect();
    manifests.sort();
    Ok(manifests)
}
