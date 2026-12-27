use super::cut_pyproject_facts::cut_pyproject_facts;
use super::file_error_why::file_error_why;
use super::regular_file_refusal::regular_file_refusal;
use super::restore_between_files::restore_between_files;
use super::restore_facts::RestoreFacts;
use super::ruff_files_there::ruff_files_there;
use super::settings_file_at::settings_file_at;
use crate::home_files::ImportRecord;
use ports::{FileError, Files};
use std::path::Path;

pub(crate) fn restore_facts_of(files: &dyn Files, record: &ImportRecord) -> RestoreFacts {
    let is_there = |file: &str| files.read_link_info(Path::new(file)).is_ok();
    let settings = Path::new(&record.settings);
    let (pyproject_not_file, text) = if record.renamed.is_none() && record.cut_to.is_some() {
        cut_pyproject_facts(regular_file_refusal(files, settings), || read(files, settings))
    } else {
        (None, Ok(None))
    };
    let read_settings = |file: &Path| match settings_file_at(files, file) {
        Ok(true) => files.read_bytes(file).map(Some).map_err(|e| file_error_why(&e)),
        _ => Ok(None),
    };
    RestoreFacts {
        old_there: record.renamed.as_ref().or(record.cut_to.as_ref()).is_some_and(|old| is_there(old)),
        settings_there: is_there(&record.settings),
        ruff_files_there: ruff_files_there(settings.parent(), &|file| settings_file_at(files, file)),
        between_files: restore_between_files(&record.rules, &record.settings, &read_settings),
        pyproject_not_file,
        pyproject: text,
    }
}

fn read(files: &dyn Files, file: &Path) -> Result<Option<String>, String> {
    match files.read_text(file) {
        Ok(text) => Ok(Some(text)),
        Err(FileError::NotFound) => Ok(None),
        Err(e) => Err(file_error_why(&e)),
    }
}
