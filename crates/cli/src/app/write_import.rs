use crate::file_error_io::file_error_io;
use super::import_failure::ImportFailure;
use super::import_plan::ImportPlan;
use super::import_record_of::import_record_of;
use super::move_settings::move_settings;
use super::parse_rule_file_at::parse_rule_file_at;
use super::write_new::write_new;
use super::imports_folders::IMPORTS_FOLDERS;
use super::imports_path::imports_path;
use crate::home_files::{
    import_record_line, restore_record_line, try_append_under_home, utc_rfc3339, ImportRecord, IMPORTS_FILE,
};
use crate::write_through_temp::write_through_temp;
use ports::Files;
use std::path::Path;

pub(crate) fn write_import(
    files: &dyn Files,
    plan: &ImportPlan,
    home: &Path,
    now: u64,
) -> Result<ImportRecord, ImportFailure> {
    let failed = |e: std::io::Error| ImportFailure::Failed(e.to_string());
    let mode = files.read_info(&plan.rules).map_err(|e| failed(file_error_io(&plan.rules, &e)))?.mode;
    let put_rules = |text: &str| write_through_temp(files, &plan.rules, text.as_bytes(), mode);
    put_rules(&plan.edit.text).map_err(failed)?;
    if let Err(problems) = parse_rule_file_at(files, &plan.rules) {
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
            if let Err(e) = files.remove_temp_file(file) {
                why.push_str(&format!("; removing {} failed: {e}", file.display()));
            }
        }
        why
    };
    if let Some((file, text)) = &plan.tao_ruff {
        write_new(files, file, text).map_err(|e| ImportFailure::Failed(undo(e.to_string(), false)))?;
    }
    let imports = imports_path(home);
    let record = import_record_of(plan, now);
    if let Err(e) = try_append_under_home(files, home, &IMPORTS_FOLDERS, IMPORTS_FILE, &import_record_line(&record)) {
        let why = format!("the import record {} could not be written: {e}", imports.display());
        return Err(ImportFailure::Failed(undo(why, true)));
    }
    if let Err(e) = move_settings(files, plan) {
        let mut why = undo(e.to_string(), true);
        let close = restore_record_line(&utc_rfc3339(now), &record.folder, &record.time);
        if let Err(e) = try_append_under_home(files, home, &IMPORTS_FOLDERS, IMPORTS_FILE, &close) {
            why.push_str(&format!("; closing its line in {} failed: {e}", imports.display()));
        }
        return Err(ImportFailure::Failed(why));
    }
    Ok(record)
}
