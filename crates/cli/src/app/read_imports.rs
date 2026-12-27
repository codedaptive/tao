use super::imports_path::imports_path;
use super::imports_place::ImportsPlace;
use crate::home_files::{open_imports, read_under_home, ImportRecord, IMPORTS_FILE};
use std::fs;

pub(crate) fn read_imports<'a>(place: impl Into<ImportsPlace<'a>>) -> Result<Vec<ImportRecord>, String> {
    let place = place.into();
    if let Some(text) = read_under_home(Some(place.root), place.folders, IMPORTS_FILE) {
        return Ok(open_imports(&text));
    }
    let path = imports_path(place);
    match fs::symlink_metadata(&path) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        _ => Err(format!(
            "the import record {} cannot be read: it is not a plain UTF-8 file under the home folder",
            path.display()
        )),
    }
}
