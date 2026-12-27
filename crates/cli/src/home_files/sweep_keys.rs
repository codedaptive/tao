use super::{folder_under_home, sweep_keys_in, SESSIONS_FOLDERS};
use std::path::Path;

pub(crate) fn sweep_keys(home: Option<&Path>, own: &str, now: u64, idle_secs: u64) {
    if let Some(folder) = folder_under_home(home, &SESSIONS_FOLDERS) {
        sweep_keys_in(&folder, own, now, idle_secs);
    }
}
