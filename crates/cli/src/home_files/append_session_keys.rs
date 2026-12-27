use super::{
    append_through_links, append_under_home, folder_under_home, plain_session_name, sweep_keys, sweep_keys_in,
    StateBound, SESSIONS_FOLDERS,
};
use crate::metadata_refusal::metadata_refusal;
use crate::refusal_overrides::RefusalOverrides;
use rules::HomeSetting;
use std::fs;
use std::path::Path;

pub(crate) fn append_session_keys(
    files: &dyn ports::Files,
    home: Option<&Path>,
    session: &str,
    keys: &[String],
    bound: &StateBound,
    now: u64,
    overrides: &RefusalOverrides,
) {
    if keys.is_empty() || !plain_session_name(session) {
        return;
    }
    let file_name = format!("{session}.keys");
    let text = keys.join("\n");
    let adding = u64::try_from(text.len()).unwrap_or(u64::MAX).saturating_add(1);
    let restart = |file: &Path| {
        let full = fs::symlink_metadata(file).is_ok_and(|looked| {
            metadata_refusal(&looked, false).is_none()
                && looked.len() > 0
                && looked.len().saturating_add(adding) > bound.keys_bytes
        });
        if full {
            let _ = fs::remove_file(file);
        }
    };
    if overrides.has(HomeSetting::RecordsThroughLinks) {
        let written = append_through_links(files, home, &SESSIONS_FOLDERS, &file_name, &text, |file| {
            restart(file);
            true
        });
        if let Some(folder) = written {
            sweep_keys_in(&folder, &file_name, now, bound.keys_idle_secs);
        }
        return;
    }
    if let Some(folder) = folder_under_home(home, &SESSIONS_FOLDERS) {
        restart(&folder.join(&file_name));
    }
    if append_under_home(files, home, &SESSIONS_FOLDERS, &file_name, &text) {
        sweep_keys(home, &file_name, now, bound.keys_idle_secs);
    }
}
