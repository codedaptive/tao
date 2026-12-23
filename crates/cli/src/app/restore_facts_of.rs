//! `restore_facts_of`: the facts `check_restore` judges a restore on, read from the disk.
//! No sibling test file: it looks at the project's files on the disk; the integration tests in
//! integration/import_restore_tests.rs and uninstall_restore_tests.rs cover it.

use super::cut_pyproject_facts::cut_pyproject_facts;
use super::regular_file_refusal::regular_file_refusal;
use super::restore_between_files::restore_between_files;
use super::restore_facts::RestoreFacts;
use super::ruff_settings_names::RUFF_SETTINGS_NAMES;
use super::settings_file_at::settings_file_at;
use crate::home_files::ImportRecord;
use std::fs;
use std::io::ErrorKind;
use std::path::Path;

pub(crate) fn restore_facts_of(record: &ImportRecord) -> RestoreFacts {
    let is_there = |file: &str| fs::symlink_metadata(file).is_ok();
    let settings = Path::new(&record.settings);
    let (pyproject_not_file, text) = if record.renamed.is_none() && record.cut_to.is_some() {
        cut_pyproject_facts(regular_file_refusal(settings), || read(settings))
    } else {
        (None, Ok(None))
    };
    let read_settings = |file: &Path| match settings_file_at(file) {
        Ok(true) => fs::read(file).map(Some).map_err(|e| e.to_string()),
        _ => Ok(None),
    };
    RestoreFacts {
        old_there: record.renamed.as_ref().or(record.cut_to.as_ref()).is_some_and(|old| is_there(old)),
        settings_there: is_there(&record.settings),
        ruff_files_there: ruff_files_there(settings.parent()),
        between_files: restore_between_files(&record.rules, &record.settings, &read_settings),
        pyproject_not_file,
        pyproject: text,
    }
}

/// The paths of `.ruff.toml` and `ruff.toml` in `folder` that `settings_file_at` finds are regular files (a link is
/// followed; an error counts as not there), in that order.
fn ruff_files_there(folder: Option<&Path>) -> Vec<String> {
    let Some(folder) = folder else { return Vec::new() };
    RUFF_SETTINGS_NAMES
        .iter()
        .filter(|name| **name != "pyproject.toml")
        .map(|name| folder.join(name))
        .filter(|file| settings_file_at(file).unwrap_or(false))
        .map(|file| file.to_string_lossy().into_owned())
        .collect()
}

/// The file's text; `Ok(None)` when nothing is there; why it could not be read otherwise.
fn read(file: &Path) -> Result<Option<String>, String> {
    match fs::read_to_string(file) {
        Ok(text) => Ok(Some(text)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.to_string()),
    }
}
