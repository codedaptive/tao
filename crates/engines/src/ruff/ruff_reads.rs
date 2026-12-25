use super::settings::{project_settings_of, ruff_settings_file_in, rule_settings_file};
use crate::config_missing::config_missing;
use crate::held_text::held_text;
use crate::reads_at::ReadsAt;
use crate::unreadable_why::unreadable_why;
use ports::FileError;
use rules::Rule;
use std::cell::RefCell;
use std::path::{Path, PathBuf};

pub(crate) fn ruff_reads(rule: &Rule, at: &ReadsAt) -> Result<Vec<PathBuf>, String> {
    let read = |path: &Path| held_text(path, at.fs)?.ok_or(FileError::NotFound);
    let found = ruff_settings_file_in(at.folder, at.top, &read);
    let Some(path) = rule_settings_file(rule, at.folder, found.as_deref()) else {
        return Ok(Vec::new());
    };
    let paths = RefCell::new(Vec::new());
    let why = RefCell::new(None);
    let _ = project_settings_of(&path, &|file| {
        let text = read(file);
        match &text {
            Ok(_) => paths.borrow_mut().push(file.to_path_buf()),
            Err(err) if config_missing(err) => {}
            Err(err) => { let _ = (unreadable_why, err, &why); paths.borrow_mut().push(file.to_path_buf()) }
        }
        text
    });
    why.into_inner().map_or_else(|| Ok(paths.into_inner()), Err)
}
