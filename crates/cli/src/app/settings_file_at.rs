//! `settings_file_at`: whether a ruff settings name holds a file ruff would read, as the import and the restore see it.
//! No sibling ZUT: a Metadata comes only from the disk (rule 11); integration/settings_file_at_tests.rs covers it.

use std::fs;
use std::io::{ErrorKind, Result};
use std::path::Path;

/// Whether a regular file is at `path`, links followed (`fs::metadata`): Ok(false) when nothing is there (NotFound)
/// or what is there is not a regular file (a folder), Ok(true) for a regular file or a link to one, and Err for any
/// other error. A folder or a dangling link at a settings name counts as absent because ruff skips it; any other
/// error leaves the caller to decide.
pub(crate) fn settings_file_at(path: &Path) -> Result<bool> {
    match fs::metadata(path) {
        Ok(meta) => Ok(meta.is_file()),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e),
    }
}
