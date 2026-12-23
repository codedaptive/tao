use std::ffi::{OsStr, OsString};

pub fn effective_path(
    env: &[(OsString, OsString)],
    env_remove: &[OsString],
    process_path: Option<&OsStr>,
) -> Option<OsString> {
    if let Some((_, value)) = env.iter().rev().find(|(name, _)| is_path(name)) {
        return Some(value.clone());
    }
    if env_remove.iter().any(|name| is_path(name)) {
        return None;
    }
    process_path.map(OsStr::to_os_string)
}

#[cfg(not(windows))]
fn is_path(name: &OsStr) -> bool {
    name == "PATH"
}

#[cfg(windows)]
fn is_path(name: &OsStr) -> bool {
    name.eq_ignore_ascii_case("PATH")
}
