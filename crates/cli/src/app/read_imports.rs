//! `read_imports`: the open imports of `imports.jsonl`, for a restore and for uninstall.
//! No sibling test file: it reads under the home folder on the disk; `open_imports` has the parsing and its own
//! unit test, and the integration tests in integration/import_restore_tests.rs and uninstall_restore_tests.rs cover this.

use super::imports_folders::IMPORTS_FOLDERS;
use super::imports_path::imports_path;
use crate::home_files::{open_imports, read_under_home, ImportRecord, IMPORTS_FILE};
use std::fs;
use std::path::Path;

/// The imports no restore has closed, newest first (`open_imports`), read through `read_under_home`. Nothing at the
/// record's path is no imports. Err naming the record when something is there that `read_under_home` will not read:
/// a symbolic link, not a plain file, a folder on its way refused, or not UTF-8.
pub(crate) fn read_imports(home: &Path) -> Result<Vec<ImportRecord>, String> {
    if let Some(text) = read_under_home(Some(home), &IMPORTS_FOLDERS, IMPORTS_FILE) {
        return Ok(open_imports(&text));
    }
    let path = imports_path(home);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        _ => Err(format!(
            "the import record {} cannot be read: it is not a plain UTF-8 file under the home folder",
            path.display()
        )),
    }
}
