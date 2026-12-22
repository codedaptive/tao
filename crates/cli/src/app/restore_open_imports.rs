use super::read_imports::read_imports;
use super::restore_import::restore_import;
use std::fs;
use std::io::{ErrorKind, Write};
use std::path::Path;

pub(crate) fn restore_open_imports(
    files: &dyn ports::Files,
    home: &Path,
    now: u64,
    out: &mut dyn Write,
) -> Result<(), String> {
    for record in read_imports(home)? {
        if matches!(fs::symlink_metadata(&record.folder), Err(e) if e.kind() == ErrorKind::NotFound) {
            let _ = writeln!(out, "skipped {}: it is no longer there", record.folder);
            continue;
        }
        restore_import(files, &record, home, now, out).map_err(|refusal| {
            format!("cannot restore the ruff settings of {}: {} ({})", record.folder, refusal.what, refusal.fix)
        })?;
    }
    Ok(())
}
