//! `windows_home_env`: the Windows session and per-user folders under a test home, for a child's env; the world
//! target's `approvals_repo`, `rules_loosened_real` and `ruff_settings_proof_real` use it.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

use crate::windows_session::WINDOWS_SESSION;

/// On Windows, the `WINDOWS_SESSION` variables the parent has, then USERPROFILE as `home` and APPDATA and LOCALAPPDATA
/// under it, which it makes; elsewhere nothing, since `HOME` already keeps the run off the real home (SPEC-platforms,
/// The home folder).
pub fn windows_home_env(home: &Path) -> Vec<(OsString, OsString)> {
    if !cfg!(windows) {
        return Vec::new();
    }
    let roaming = home.join("AppData").join("Roaming");
    let local = home.join("AppData").join("Local");
    for folder in [&roaming, &local] {
        fs::create_dir_all(folder).unwrap_or_else(|e| panic!("cannot make {}: {e}", folder.display()));
    }
    let mut env: Vec<(OsString, OsString)> =
        WINDOWS_SESSION.iter().filter_map(|var| std::env::var_os(var).map(|value| (var.into(), value))).collect();
    env.extend([
        ("USERPROFILE".into(), home.as_os_str().into()),
        ("APPDATA".into(), roaming.into()),
        ("LOCALAPPDATA".into(), local.into()),
    ]);
    env
}
