//! `restore_open_imports`: every import the record holds put back, the first step of `cctao uninstall`
//! (SPEC-engine-settings, 3).
//! No sibling ZUT: it reads the record and restores on the disk (rule 11); the ZIT
//! integration/uninstall_restore_tests.rs covers it.

use super::read_imports::read_imports;
use super::restore_import::restore_import;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

/// Each import `read_imports` finds open under `home`, newest first: one whose repository folder is no longer there
/// prints `skipped <folder>: it is no longer there` on `out`; the others are `restore_import`ed at `now`. Stops at
/// the first refusal: Err `cannot restore the ruff settings of <folder>: <what> (<fix>)`. A record that cannot be
/// read is Err too, naming it. Write errors on `out` are ignored.
pub(crate) fn restore_open_imports(home: &Path, now: u64, out: &mut dyn Write) -> Result<(), String> {
    for record in read_imports(home)? {
        if matches!(fs::symlink_metadata(&record.folder), Err(e) if e.kind() == ErrorKind::NotFound) {
            let _ = writeln!(out, "skipped {}: it is no longer there", record.folder);
            continue;
        }
        restore_import(&record, home, now, out).map_err(|refusal| {
            format!("cannot restore the ruff settings of {}: {} ({})", record.folder, refusal.what, refusal.fix)
        })?;
    }
    Ok(())
}
