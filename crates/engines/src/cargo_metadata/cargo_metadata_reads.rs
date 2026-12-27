use crate::cargo_inputs::cargo_inputs;
use crate::reads_at::ReadsAt;
use program_path::joined_parts;
use rules::Rule;
use std::path::PathBuf;

pub(crate) fn cargo_metadata_reads(_rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let manifests: Vec<_> = at.files.iter().map(|file| joined_parts(at.folder, file.as_str())).collect();
    cargo_inputs(at, at.folder, &manifests)
}
