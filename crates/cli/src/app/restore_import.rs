//! `restore_import`: one import put back (SPEC-engine-settings, 3), for `cctao import ruff --restore` and for
//! `cctao uninstall`.
//! No sibling ZUT: it renames and writes the project's files and the record on the disk (rule 11); the ZITs in
//! integration/import_restore_tests.rs and uninstall_restore_tests.rs cover it.

use super::check_restore::check_restore;
use super::file_mode::file_mode;
use super::import_hash::import_hash;
use super::imports_folders::IMPORTS_FOLDERS;
use super::imports_path::imports_path;
use super::restore_facts_of::restore_facts_of;
use super::restore_refusal::RestoreRefusal;
use crate::home_files::{restore_record_line, try_append_under_home, utc_rfc3339, ImportRecord, IMPORTS_FILE};
use crate::ruff_import::pyproject::put_back_ruff_tables;
use crate::write_through_temp::write_through_temp;
use std::fs;
use std::io::{self, Write};
use std::path::Path;

/// Puts `record`'s import back at `now`, once `check_restore` passes on what `restore_facts_of` finds (a
/// refusal changes nothing):
/// - the `.old` file renamed back (`renamed <old> back to <settings>` on `out`); or the cut tables put back into
///   pyproject.toml with `put_back_ruff_tables`, exactly when its bytes still have the recorded hash, written through
///   `write_through_temp` keeping its mode (`put the [tool.ruff] tables back into <pyproject.toml>`, then each line
///   it says), and `pyproject.toml.ruff.old` removed;
/// - `tao-ruff.toml` removed when its bytes have the recorded hash, else kept and `kept <path>: it changed since the
///   import` printed; nothing when it is gone;
/// - `the rule file's rules are left as they are: <rules>` printed;
/// - the restore line that closes the import appended to `imports.jsonl` under `home`.
///
/// A write that fails is returned with why, and what was done before it stays done; a failed close names the record
/// and says to remove the import's line by hand. Write errors on `out` are ignored.
pub(crate) fn restore_import(
    record: &ImportRecord,
    home: &Path,
    now: u64,
    out: &mut dyn Write,
) -> Result<(), RestoreRefusal> {
    check_restore(record, &restore_facts_of(record))?;
    let settings = Path::new(&record.settings);
    if let Some(old) = &record.renamed {
        fs::rename(old, settings).map_err(|e| failed(&format!("renaming {old} back to {}: {e}", record.settings)))?;
        let _ = writeln!(out, "renamed {old} back to {}", record.settings);
    } else if let Some(cut_to) = &record.cut_to {
        put_tables_back(record, settings, out).map_err(|e| failed(&e.to_string()))?;
        fs::remove_file(cut_to).map_err(|e| failed(&format!("removing {cut_to}: {e}")))?;
    }
    let tao_ruff = Path::new(&record.rules).with_file_name("tao-ruff.toml");
    let recorded = record.written.iter().find(|file| Path::new(&file.path) == tao_ruff);
    if let (Some(recorded), Ok(bytes)) = (recorded, fs::read(&tao_ruff)) {
        if import_hash(&bytes) == recorded.hash {
            fs::remove_file(&tao_ruff).map_err(|e| failed(&format!("removing {}: {e}", tao_ruff.display())))?;
        } else {
            let _ = writeln!(out, "kept {}: it changed since the import", tao_ruff.display());
        }
    }
    let _ = writeln!(out, "the rule file's rules are left as they are: {}", record.rules);
    let close = restore_record_line(&utc_rfc3339(now), &record.folder, &record.time);
    try_append_under_home(home, &IMPORTS_FOLDERS, IMPORTS_FILE, &close).map_err(|e| {
        let imports = imports_path(home);
        RestoreRefusal {
            what: format!("restored, but {} could not be closed: {e}", imports.display()),
            fix: format!("remove that import's line from {} by hand", imports.display()),
        }
    })
}

/// pyproject.toml's text now with the cut pieces put back, written over it keeping its mode, and what was said.
fn put_tables_back(record: &ImportRecord, pyproject: &Path, out: &mut dyn Write) -> io::Result<()> {
    let naming = |e: io::Error| io::Error::new(e.kind(), format!("{}: {e}", pyproject.display()));
    let now = fs::read_to_string(pyproject).map_err(naming)?;
    let recorded = record.written.iter().find(|file| Path::new(&file.path) == pyproject);
    let exact = recorded.is_some_and(|file| file.hash == import_hash(now.as_bytes()));
    let put = put_back_ruff_tables(&now, &record.cut, exact);
    write_through_temp(pyproject, &mut put.text.as_bytes(), file_mode(pyproject).map_err(naming)?)?;
    let _ = writeln!(out, "put the [tool.ruff] tables back into {}", pyproject.display());
    for line in &put.said {
        let _ = writeln!(out, "{line}");
    }
    Ok(())
}

fn failed(what: &str) -> RestoreRefusal {
    RestoreRefusal { what: what.to_string(), fix: "Fix the cause above, then run the command again.".to_string() }
}
