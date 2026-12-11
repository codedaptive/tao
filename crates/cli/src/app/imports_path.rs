//! `imports_path`: where the record of `cctao import ruff` is, for the messages that name it.

use super::imports_folders::IMPORTS_FOLDERS;
use crate::home_files::IMPORTS_FILE;
use std::path::{Path, PathBuf};

/// `<home>/.local/state/cctao/imports.jsonl`.
pub(crate) fn imports_path(home: &Path) -> PathBuf {
    IMPORTS_FOLDERS.iter().fold(home.to_path_buf(), |folder, name| folder.join(name)).join(IMPORTS_FILE)
}
