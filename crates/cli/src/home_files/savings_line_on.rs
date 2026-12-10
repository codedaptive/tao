//! `savings_line_on`: whether `cctao check` opens its text with the tokens-saved line (SPEC-savings, The switch).

use super::plain_session_name;

/// The first that applies decides: CCTAO_TOKENS_SAVED `1` turns the line on and `0` off (any other value is
/// ignored); then `config`, the config's `savings_line` (None when it is not set or the file could not be used); then
/// the session step (`line_session`); else off.
pub(crate) fn savings_line_on(env: &dyn Fn(&str) -> Option<String>, config: Option<bool>) -> bool {
    match env("CCTAO_TOKENS_SAVED").as_deref() {
        Some("1") => true,
        Some("0") => false,
        _ => config.unwrap_or_else(|| line_session(env)),
    }
}

/// The session step: CODETEAM_SESSION set, not empty and a plain file name turns the line on, so codeteam's teams
/// keep it. CCTAO_SESSION names the session only and never turns the line on, so a user who sets it still has the
/// line off by default.
fn line_session(env: &dyn Fn(&str) -> Option<String>) -> bool {
    env("CODETEAM_SESSION").is_some_and(|name| plain_session_name(&name))
}
