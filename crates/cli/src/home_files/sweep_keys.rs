//! `sweep_keys`: removes the session keys files no session has written for a while.
//! No sibling unit test: it reads and removes files on the disk; app/integration/state_bound_tests.rs covers it.

use std::fs;
use std::path::Path;
use std::time::UNIX_EPOCH;

use super::{folder_under_home, SESSIONS_FOLDERS};
use crate::metadata_refusal::metadata_refusal;

/// Removes each file named `*.keys` in `<home>/.local/state/cctao/sessions` other than `own` that is a regular file
/// (`metadata_refusal`, looked at without following a link, so a link entry is never removed) last modified more than
/// `idle_secs` before `now` (seconds since the Unix epoch). The folders are checked by `folder_under_home`. Any
/// failure is silent: a file that cannot be looked at or removed is left.
pub(crate) fn sweep_keys(home: Option<&Path>, own: &str, now: u64, idle_secs: u64) {
    let Some(folder) = folder_under_home(home, &SESSIONS_FOLDERS) else {
        return;
    };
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
