//! `append_session_keys`: adds the keys of the runs a check counted to its session's store under the home folder.
//! Tested through app/integration/run_check_home_tests.rs: it writes the disk.

use super::{append_under_home, plain_session_name, SESSIONS_FOLDERS};
use std::path::Path;

/// Appends `keys`, one per line, to `<home>/.local/state/cctao/sessions/<session>.keys` in one write, as
/// `append_under_home` writes (missing folders made, no link written through, any failure silent). Nothing when
/// `keys` is empty or `session` is not a plain file name.
pub(crate) fn append_session_keys(home: Option<&Path>, session: &str, keys: &[String]) {
    if keys.is_empty() || !plain_session_name(session) {
        return;
    }
    append_under_home(home, &SESSIONS_FOLDERS, &format!("{session}.keys"), &keys.join("\n"));
}
