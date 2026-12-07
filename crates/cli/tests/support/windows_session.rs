//! The Windows session a test gives the programs it runs. `WINDOWS_SESSION` names the variables passed from the parent
//! when it has them (the validation target's `clean_env` uses it alone); `windows_home_env` adds those, and the per-user
//! folders under a test home, to a child's env, for the world target's `approvals_repo` and `rules_loosened_real`.

use std::ffi::OsString;
use std::fs;
use std::path::Path;

/// SystemRoot, TEMP and TMP, then the machine-wide variables of a Windows session. TEMP and TMP pass from the parent
/// unchanged: they are scratch space, not where cctao, git or an engine keeps a user's own files, so the per-user
/// variables a test replaces are USERPROFILE, APPDATA and LOCALAPPDATA alone (set under the test's home), and a
/// child's `std::env::temp_dir()`, which reads TMP and TEMP on Windows, is the parent's (SPEC-platforms, The home
/// folder).
pub const WINDOWS_SESSION: &[&str] = &[
    "SystemRoot",
    "TEMP",
    "TMP",
    "windir",
    "SystemDrive",
    "ProgramData",
    "ProgramFiles",
    "ProgramFiles(x86)",
    "ProgramW6432",
    "CommonProgramFiles",
    "CommonProgramFiles(x86)",
    "ALLUSERSPROFILE",
    "PUBLIC",
    "PATHEXT",
    "OS",
    "PROCESSOR_ARCHITECTURE",
    "NUMBER_OF_PROCESSORS",
];

/// On Windows, the `WINDOWS_SESSION` variables the parent has, then USERPROFILE as `home` and APPDATA and LOCALAPPDATA
/// under it, which it makes; elsewhere nothing, since `HOME` already keeps the run off the real home (SPEC-platforms,
/// The home folder).
// The validation target includes this file for WINDOWS_SESSION alone, so this fn is unused there.
#[allow(dead_code)]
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
