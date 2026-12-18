use std::path::{Path, PathBuf};

pub(crate) fn canonical_folder(folder: &Path) -> Result<PathBuf, String> {
    std::fs::canonicalize(folder)
        .map_err(|e| format!("cannot resolve the rule file's folder {}: {e}", folder.display()))
}
