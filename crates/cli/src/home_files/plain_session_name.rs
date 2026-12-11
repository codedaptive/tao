//! `plain_session_name`: whether a session name (CCTAO_SESSION or CODETEAM_SESSION) can name the session's file
//! under the home folder.

/// Whether `name` is a plain file name on unix and on Windows, so `<name>.keys` stays in the sessions folder: not
/// empty, and no `/`, `\`, `:` (a drive or stream on Windows), NUL or `..`. A name that is not plain is no session
/// (`pick_session`).
pub(crate) fn plain_session_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':', '\0']) && !name.contains("..")
}
