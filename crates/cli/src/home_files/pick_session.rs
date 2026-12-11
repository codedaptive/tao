//! `pick_session`: the session `cctao check` counts in, from the environment.

use super::plain_session_name;

/// CCTAO_SESSION when it is set and not empty, else CODETEAM_SESSION when it is set and not empty, else None; the
/// name picked is then None when it is not a plain file name (`plain_session_name`). A CCTAO_SESSION that is not plain
/// gives None: it does not fall through to CODETEAM_SESSION, since the user named a session that cannot be kept.
pub(crate) fn pick_session(env: &dyn Fn(&str) -> Option<String>) -> Option<String> {
    ["CCTAO_SESSION", "CODETEAM_SESSION"]
        .into_iter()
        .find_map(|name| env(name).filter(|value| !value.is_empty()))
        .filter(|name| plain_session_name(name))
}
