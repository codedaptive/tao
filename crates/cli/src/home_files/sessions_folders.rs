//! `SESSIONS_FOLDERS`: where the session stores live under the home folder.

/// The folders, under the home folder, of each session's `<session>.keys` file: `.local/state/cctao/sessions`.
pub(crate) const SESSIONS_FOLDERS: [&str; 4] = [".local", "state", "cctao", "sessions"];
