use super::{options_files, pubspec_root};
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn dart_reads(_rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let root = pubspec_root(at.folder, at.top, at.fs).ok().flatten().unwrap_or_else(|| at.folder.to_path_buf());
    let Ok(chains) = options_files(at.folder, at.top, &root, at.fs) else { return Vec::new() };
    std::iter::once(root.join("pubspec.yaml")).chain(chains.into_iter().flatten().map(|(path, _)| path)).collect()
}
