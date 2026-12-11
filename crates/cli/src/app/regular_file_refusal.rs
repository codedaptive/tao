//! `regular_file_refusal`: why a project file an import or a restore writes is not to be written through.
//! No sibling test file: a Metadata comes only from the disk; the integration tests in integration/import_restore_tests.rs
//! cover it.

use crate::metadata_refusal::metadata_refusal;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

/// `<file> is a symbolic link`, `<file> is not a file` (or, on Windows, `<file> is a reparse point`) when
/// `fs::symlink_metadata` finds that at `file`, as `metadata_refusal` says; `cannot look at <file>: <why>` when it
/// fails for another reason than nothing being there. None for a regular file and for nothing there: whether the file
/// must be there is the caller's to say. The link is looked at, never followed, so writing in place of it cannot
/// replace the link or write where it points.
pub(crate) fn regular_file_refusal(file: &Path) -> Option<String> {
    match fs::symlink_metadata(file) {
        Ok(looked) => metadata_refusal(&looked, false).map(|why| format!("{} {why}", file.display())),
        Err(e) if e.kind() == ErrorKind::NotFound => None,
        Err(e) => Some(format!("cannot look at {}: {e}", file.display())),
    }
}
