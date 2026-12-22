use super::settings::{project_settings_of, ruff_settings_file_in, rule_settings_file};
use crate::reads_at::ReadsAt;
use ports::FileError;
use rules::Rule;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

pub(crate) fn ruff_reads(rule: &Rule, at: &ReadsAt) -> Vec<PathBuf> {
    let read = |path: &Path| (at.read)(path).ok_or(FileError::NotFound);
    let found = ruff_settings_file_in(at.folder, at.top, &read);
    let Some(path) = rule_settings_file(rule, at.folder, found.as_deref()) else {
        return Vec::new();
    };
    let paths = RefCell::new(Vec::new());
    let _ = project_settings_of(&path, &|file| {
        let text = read(file)?;
        paths.borrow_mut().push(file.to_path_buf());
        Ok(text)
    });
    paths.into_inner()
}
