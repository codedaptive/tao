//! `write_new`: a file the import makes, never one already there.
//! No sibling test file: it writes to the disk; the integration tests in integration/import_restore_tests.rs cover it.

use std::fs::{self, OpenOptions};
use std::io::{self, Write};
use std::path::Path;

/// Creates `file` (`create_new`, so nothing there, a symbolic link included, is followed or overwritten) holding
/// `text`. When the write fails after the create, the file is removed. The error names `file`.
pub(crate) fn write_new(file: &Path, text: &str) -> io::Result<()> {
    let naming = |e: io::Error| io::Error::new(e.kind(), format!("{}: {e}", file.display()));
    let mut handle = OpenOptions::new().write(true).create_new(true).open(file).map_err(naming)?;
    handle.write_all(text.as_bytes()).map_err(|e| {
        let _ = fs::remove_file(file);
        naming(e)
    })
}
