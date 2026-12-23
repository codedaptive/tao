use std::fs;
use std::path::Path;

use super::{append_under_home, folder_under_home};
use crate::metadata_refusal::metadata_refusal;

pub(crate) fn append_log(
    files: &dyn ports::Files,
    home: Option<&Path>,
    folders: &[&str],
    file_name: &str,
    line: &str,
    max_bytes: u64,
) {
    if let Some(folder) = folder_under_home(home, folders) {
        let adding = u64::try_from(line.len()).unwrap_or(u64::MAX).saturating_add(1);
        if !rotated_if_full(&folder, file_name, adding, max_bytes) {
            return;
        }
    }
    append_under_home(files, home, folders, file_name, line);
}

/// Whether the append may go on: true when `folder/file_name` is not a regular file of `S > 0` bytes with
/// `S + adding > max_bytes`, or was renamed to `<file_name>.1`; false when that rename is refused or fails.
fn rotated_if_full(folder: &Path, file_name: &str, adding: u64, max_bytes: u64) -> bool {
    let file = folder.join(file_name);
    let full = fs::symlink_metadata(&file).is_ok_and(|looked| {
        metadata_refusal(&looked, false).is_none() && looked.len() > 0 && looked.len().saturating_add(adding) > max_bytes
    });
    if !full {
        return true;
    }
    let older = folder.join(format!("{file_name}.1"));
    let older_ok = match fs::symlink_metadata(&older) {
        Ok(looked) => metadata_refusal(&looked, false).is_none(),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
    older_ok && fs::rename(&file, &older).is_ok()
}
