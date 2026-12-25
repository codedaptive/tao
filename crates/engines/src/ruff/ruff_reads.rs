use super::settings::{project_settings_of, ruff_settings_file_in, rule_settings_file};
use crate::config_missing::config_missing;
use crate::held_text::held_text;
use crate::reads_at::ReadsAt;
use ports::FileError;
use rules::Rule;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

pub(crate) fn ruff_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let read = |path: &Path| held_text(path, at.fs)?.ok_or(FileError::NotFound);
    let found = ruff_settings_file_in(at.folder, at.top, &read);
    let Some(path) = rule_settings_file(rule, at.folder, found.as_deref()) else {
        return Vec::new();
    };
    let paths = RefCell::new(Vec::new());
    let _ = project_settings_of(&path, &|file| {
        let text = read(file);
        if text.is_ok() && !text.as_ref().is_err_and(config_missing) {
            paths.borrow_mut().push(file.to_path_buf());
        }
        text
    });
    paths.into_inner()
}
