use crate::metadata_refusal::metadata_refusal;
use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

pub(super) fn sweep_keys_in(folder: &Path, own: &str, now: u64, idle_secs: u64) {
    let Ok(entries) = fs::read_dir(folder) else {
        return;
    };
    for entry in entries.flatten() {
        if !entry.file_name().to_str().is_some_and(|name| name.ends_with(".keys") && name != own) {
            continue;
        }
        let path = entry.path();
        let idle = fs::symlink_metadata(&path).ok().filter(|looked| metadata_refusal(looked, false).is_none()).and_then(
            |looked| Some(now.saturating_sub(looked.modified().ok()?.duration_since(UNIX_EPOCH).ok()?.as_secs())),
        );
        if idle.is_some_and(|idle| idle > idle_secs) {
            let _ = fs::remove_file(path);
        }
    }
}
