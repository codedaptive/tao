//! `plain_session_name`: whether a CODETEAM_SESSION value can name the session's file under the home folder.

/// Whether `name` is a plain file name on unix and on Windows, so `<name>.keys` stays in the sessions folder: not
/// empty, and no `/`, `\`, `:` (a drive or stream on Windows), NUL or `..`. A session whose name is not plain counts
/// nothing.
pub(crate) fn plain_session_name(name: &str) -> bool {
    !name.is_empty() && !name.contains(['/', '\\', ':', '\0']) && !name.contains("..")
}
