use super::settings::{project_settings_of, ruff_settings_file_in, rule_settings_file};
use crate::reads_at::ReadsAt;
use rules::Rule;
use std::cell::RefCell;
use std::path::PathBuf;

pub(crate) fn ruff_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let found = ruff_settings_file_in(at.folder, at.top, at.read);
    let Some(path) = rule_settings_file(rule, at.folder, found.as_deref()) else {
        return Vec::new();
    };
    let paths = RefCell::new(Vec::new());
    let _ = project_settings_of(&path, &|file| {
        let text = (at.read)(file)?;
        paths.borrow_mut().push(file.to_path_buf());
        Some(text)
    });
    paths.into_inner()
}
