//! `move_settings`: the last step of an import, the project's ruff settings moved out of ruff's way.
//! No sibling test file: it renames and writes on the disk; the integration tests in integration/import_restore_tests.rs
//! cover it.

use super::file_mode::file_mode;
use super::import_plan::ImportPlan;
use super::write_new::write_new;
use crate::write_through_temp::write_through_temp;
use std::fs;
use std::io;

/// Renames `.ruff.toml` or `ruff.toml` to its `.old` name; or writes pyproject.toml's cut tables, joined, into
/// `pyproject.toml.ruff.old` (`write_new`) and then pyproject.toml's kept text over it through `write_through_temp`,
/// keeping its mode. When that last write fails, `pyproject.toml.ruff.old` is removed again, so a failure leaves
/// the settings where they were. The error names the file, bar a failure to read pyproject.toml's mode.
pub(crate) fn move_settings(plan: &ImportPlan) -> io::Result<()> {
    let Some(cut) = &plan.cut else {
        return fs::rename(&plan.settings, &plan.old).map_err(|e| {
            io::Error::new(e.kind(), format!("renaming {} to {}: {e}", plan.settings.display(), plan.old.display()))
        });
    };
    let pieces: String = cut.pieces.iter().map(|piece| piece.bytes.as_str()).collect();
    write_new(&plan.old, &pieces)?;
    let kept =
        file_mode(&plan.settings).and_then(|mode| write_through_temp(&plan.settings, &mut cut.kept.as_bytes(), mode));
    if kept.is_err() {
        let _ = fs::remove_file(&plan.old);
    }
    kept
}
