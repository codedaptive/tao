//! `write_import`: an import's writes, in the order SPEC-engine-settings 2 sets, each undone when a later one fails.
//! No sibling ZUT: it writes the project's files and the record on the disk (rule 11); the ZITs in
//! integration/import_restore_tests.rs and uninstall_restore_tests.rs cover it.

use super::file_mode::file_mode;
use super::import_failure::ImportFailure;
use super::import_plan::ImportPlan;
use super::import_record_of::import_record_of;
use super::move_settings::move_settings;
use super::write_new::write_new;
use super::imports_folders::IMPORTS_FOLDERS;
use super::imports_path::imports_path;
use crate::home_files::{
    import_record_line, restore_record_line, try_append_under_home, utc_rfc3339, ImportRecord, IMPORTS_FILE,
};
use crate::write_through_temp::write_through_temp;
use rules::RuleFile;
use std::fs;
use std::path::Path;

/// Runs `plan` at `now`, the record going under `home`, and returns the record written:
/// 1. the rule file's edited text through `write_through_temp`, keeping its mode, then read back with
///    `RuleFile::read`: when it does not read, the original text goes back and the problems are returned;
/// 2. `tao-ruff.toml` when planned (`write_new`);
/// 3. the record's line appended to `imports.jsonl` (`try_append_under_home`);
/// 4. the settings moved (`move_settings`); when that fails, the record gains the restore line that closes it.
///
/// A failure at 2 to 4 undoes what was written before it (the rule file's original text put back, `tao-ruff.toml`
/// removed) and is returned as one line; when an undo fails too, that is added to the line.
pub(crate) fn write_import(plan: &ImportPlan, home: &Path, now: u64) -> Result<ImportRecord, ImportFailure> {
    let failed = |e: std::io::Error| ImportFailure::Failed(e.to_string());
    let mode = file_mode(&plan.rules).map_err(failed)?;
    let put_rules = |text: &str| write_through_temp(&plan.rules, &mut text.as_bytes(), mode);
    put_rules(&plan.edit.text).map_err(failed)?;
    if let Err(problems) = RuleFile::read(&plan.rules) {
        return match put_rules(&plan.original) {
            Ok(()) => Err(ImportFailure::Problems(problems)),
            Err(e) => {
                let why = format!("{} does not read back, and putting its text back failed: {e}", plan.rules.display());
                Err(ImportFailure::Failed(why))
            }
        };
    }
    let undo = |why: String, tao_ruff: bool| {
        let mut why = why;
        if let Err(e) = put_rules(&plan.original) {
            why.push_str(&format!("; putting the rule file back failed: {e}"));
        }
        if let Some((file, _)) = plan.tao_ruff.as_ref().filter(|_| tao_ruff) {
            if let Err(e) = fs::remove_file(file) {
                why.push_str(&format!("; removing {} failed: {e}", file.display()));
            }
        }
        why
    };
    if let Some((file, text)) = &plan.tao_ruff {
        write_new(file, text).map_err(|e| ImportFailure::Failed(undo(e.to_string(), false)))?;
    }
    let imports = imports_path(home);
    let record = import_record_of(plan, now);
    if let Err(e) = try_append_under_home(home, &IMPORTS_FOLDERS, IMPORTS_FILE, &import_record_line(&record)) {
        let why = format!("the import record {} could not be written: {e}", imports.display());
        return Err(ImportFailure::Failed(undo(why, true)));
    }
    if let Err(e) = move_settings(plan) {
        let mut why = undo(e.to_string(), true);
        let close = restore_record_line(&utc_rfc3339(now), &record.folder, &record.time);
        if let Err(e) = try_append_under_home(home, &IMPORTS_FOLDERS, IMPORTS_FILE, &close) {
            why.push_str(&format!("; closing its line in {} failed: {e}", imports.display()));
        }
        return Err(ImportFailure::Failed(why));
    }
    Ok(record)
}
