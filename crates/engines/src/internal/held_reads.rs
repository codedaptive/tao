use crate::held_or_why::held_or_why;
use std::path::PathBuf;

pub(crate) fn held_reads(
    paths: impl IntoIterator<Item = PathBuf>,
    files: &dyn ports::Files,
) -> Result<Vec<PathBuf>, String> {
    let mut held = Vec::new();
    for path in paths {
        if held_or_why(&path, files)?.is_some() {
            held.push(path);
        }
    }
    Ok(held)
}
