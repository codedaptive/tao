//! `append_session_keys`: adds the keys of the runs a check counted to its session's store under the home folder.
//! Tested through app/integration/run_check_home_tests.rs and, for the bound, app/integration/state_bound_tests.rs:
//! it writes the disk.

use super::{append_under_home, folder_under_home, plain_session_name, sweep_keys, StateBound, SESSIONS_FOLDERS};
use crate::metadata_refusal::metadata_refusal;
use std::fs;
use std::path::Path;

/// Appends `keys`, one per line, to `<home>/.local/state/cctao/sessions/<session>.keys` in one write, as
/// `append_under_home` writes (missing folders made, no link written through, any failure silent). When the file is
/// a regular file of `S > 0` bytes and `S` plus the bytes written exceeds `bound.keys_bytes`, it is removed first, so
/// the session's keys start anew. Only when the keys were written is each other idle keys file then removed
/// (`sweep_keys`, given `now` and `bound.keys_idle_secs`). Nothing when `keys` is empty or `session` is not a plain
/// file name.
pub(crate) fn append_session_keys(home: Option<&Path>, session: &str, keys: &[String], bound: &StateBound, now: u64) {
    if keys.is_empty() || !plain_session_name(session) {
        return;
    }
    let file_name = format!("{session}.keys");
    let text = keys.join("\n");
    if let Some(folder) = folder_under_home(home, &SESSIONS_FOLDERS) {
        let file = folder.join(&file_name);
        let adding = u64::try_from(text.len()).unwrap_or(u64::MAX).saturating_add(1);
        let full = fs::symlink_metadata(&file).is_ok_and(|looked| {
            metadata_refusal(&looked, false).is_none()
                && looked.len() > 0
                && looked.len().saturating_add(adding) > bound.keys_bytes
        });
        if full {
            let _ = fs::remove_file(file);
        }
    }
    if append_under_home(home, &SESSIONS_FOLDERS, &file_name, &text) {
        sweep_keys(home, &file_name, now, bound.keys_idle_secs);
    }
}
