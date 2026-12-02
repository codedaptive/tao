//! `manifests_in_scope`: the manifests a layers rule reads. It runs git and reads the real filesystem, so it has no
//! unit-test sibling: the zone integration test tests/layers.rs covers it.

use crate::source_files::source_files;
use crate::types::Stop;
use rules::{RelPath, Rule};
use std::path::{Path, PathBuf};

/// The files under `folder` (canonical) that `keep` picks and `rule`'s scope covers, relative to `folder`, sorted;
/// `source_files` lists them, and its `Stop` is this one's.
pub(crate) fn manifests_in_scope(rule: &Rule, folder: &Path, keep: fn(&Path) -> bool) -> Result<Vec<PathBuf>, Stop> {
    let mut manifests: Vec<PathBuf> = source_files(folder, keep)?
        .into_iter()
        .filter(|path| rule.applies(&RelPath::new(&path.to_string_lossy())))
        .collect();
    manifests.sort();
    Ok(manifests)
}
