use std::fs;
use std::path::Path;

use super::{append_through_links, append_under_home, folder_under_home};
use crate::refusal_overrides::RefusalOverrides;
use rules::HomeSetting;
use crate::metadata_refusal::metadata_refusal;

pub(crate) fn append_log(
    files: &dyn ports::Files,
    home: Option<&Path>,
    folders: &[&str],
    file_name: &str,
    line: &str,
    max_bytes: u64,
    overrides: &RefusalOverrides,
) {
    let adding = u64::try_from(line.len()).unwrap_or(u64::MAX).saturating_add(1);
    let rotate = |file: &Path| rotated_if_full(files, file, adding, max_bytes);
    if overrides.has(HomeSetting::RecordsThroughLinks) {
        let _ = append_through_links(files, home, folders, file_name, line, rotate);
        return;
    }
    if folder_under_home(home, folders).is_some_and(|folder| !rotate(&folder.join(file_name))) {
        return;
    }
    append_under_home(files, home, folders, file_name, line);
}

fn rotated_if_full(files: &dyn ports::Files, file: &Path, adding: u64, max_bytes: u64) -> bool {
    let full = fs::symlink_metadata(file).is_ok_and(|looked| {
        metadata_refusal(&looked, false).is_none() && looked.len() > 0 && looked.len().saturating_add(adding) > max_bytes
    });
    if !full {
        return true;
    }
    let mut older = file.as_os_str().to_owned();
    older.push(".1");
    let older = Path::new(&older);
    let older_ok = match fs::symlink_metadata(older) {
        Ok(looked) => metadata_refusal(&looked, false).is_none(),
        Err(error) => error.kind() == std::io::ErrorKind::NotFound,
    };
    older_ok && files.rename(file, older).is_ok()
}
