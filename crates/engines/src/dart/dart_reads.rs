use super::{options_files, pubspec_root};
use crate::held_reads::held_reads;
use crate::reads_at::ReadsAt;
use crate::stop_text::stop_text;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn dart_reads(_rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let _ = stop_text;
    let Ok(Some(root)) = pubspec_root(at.folder, at.top, at.fs) else { return Ok(Vec::new()) };
    let mut paths = held_reads([root.join("pubspec.yaml")], at.fs)?;
    let Ok(chains) = options_files(at.folder, at.top, &root, at.fs) else { return Ok(Vec::new()) };
    paths.extend(chains.into_iter().flatten().map(|(path, _)| path));
    Ok(paths)
}
