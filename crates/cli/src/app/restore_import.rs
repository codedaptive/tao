use super::check_restore::check_restore;
use super::import_hash::import_hash;
use super::imports_path::imports_path;
use super::imports_place::ImportsPlace;
use super::put_tables_back::put_tables_back;
use super::restore_facts_of::restore_facts_of;
use super::restore_refusal::RestoreRefusal;
use crate::home_files::{restore_record_line, try_append_under_home, utc_rfc3339, ImportRecord, IMPORTS_FILE};
use ports::{FileError, FileKind};
use std::io::Write;
use std::path::Path;

pub(crate) fn restore_import<'a>(
    files: &dyn ports::Files,
    record: &ImportRecord,
    place: impl Into<ImportsPlace<'a>>,
    now: u64,
    out: &mut dyn Write,
) -> Result<(), RestoreRefusal> {
    check_restore(record, &restore_facts_of(files, record))?;
    let settings = Path::new(&record.settings);
    if let Some(old) = &record.renamed {
        files.rename(Path::new(old), settings).map_err(|e| failed(&format!("{old}: {e}")))?;
        let _ = writeln!(out, "renamed {old} back to {}", record.settings);
    } else if let Some(cut_to) = &record.cut_to {
        put_tables_back(files, record, settings, out).map_err(|e| failed(&e.to_string()))?;
        remove_cut_file(files, Path::new(cut_to)).map_err(|e| failed(&format!("{cut_to}: {e}")))?;
    }
    let tao_ruff = Path::new(&record.rules).with_file_name("tao-ruff.toml");
    let recorded = record.written.iter().find(|file| Path::new(&file.path) == tao_ruff);
    if let Some(recorded) = recorded {
        match files.read_bytes(&tao_ruff) {
            Ok(bytes) if import_hash(&bytes) == recorded.hash => {
                files.remove_entry(&tao_ruff).map_err(|e| failed(&format!("{}: {e}", tao_ruff.display())))?;
            }
            Ok(_) => {
                let _ = writeln!(out, "kept {}: it changed since the import", tao_ruff.display());
            }
            Err(FileError::NotFound) => {}
            Err(e) => {
                let _ = writeln!(out, "kept {}: {e}", tao_ruff.display());
            }
        }
    }
    let _ = writeln!(out, "the rule file's rules are left as they are: {}", record.rules);
    let close = restore_record_line(&utc_rfc3339(now), &record.folder, &record.time);
    let place = place.into();
    try_append_under_home(files, place.root, place.folders, IMPORTS_FILE, &close).map_err(|e| {
        let imports = imports_path(place);
        RestoreRefusal {
            what: format!("restored, but {} could not be closed: {e}", imports.display()),
            fix: format!("remove that import's line from {} by hand", imports.display()),
        }
    })
}

fn remove_cut_file(files: &dyn ports::Files, path: &Path) -> Result<(), FileError> {
    if files.read_info(path)?.kind != FileKind::File {
        return Err(FileError::NotAFile);
    }
    files.remove_entry(path)
}

fn failed(what: &str) -> RestoreRefusal {
    RestoreRefusal { what: what.to_string(), fix: "Fix the cause above, then run the command again.".to_string() }
}
