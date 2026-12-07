//! `session_keys`: the keys of the runs a session has counted, from its store under the home folder.
//! Tested through app/integration/run_check_home_tests.rs: it reads the disk.

use super::{plain_session_name, read_under_home, SESSIONS_FOLDERS};
use std::collections::HashSet;
use std::path::Path;

/// The non-empty lines of `<home>/.local/state/cctao/sessions/<session>.keys`, read as `read_under_home` reads (no
/// link followed, nothing created). Empty when `session` is not a plain file name or the store cannot be read, so
/// every run then counts as new.
pub(crate) fn session_keys(home: Option<&Path>, session: &str) -> HashSet<String> {
    if !plain_session_name(session) {
        return HashSet::new();
    }
    read_under_home(home, &SESSIONS_FOLDERS, &format!("{session}.keys"))
        .map(|text| text.lines().filter(|line| !line.is_empty()).map(str::to_string).collect())
        .unwrap_or_default()
}
