//! The environments acceptance runs programs in, built from nothing (Done 6: no tool-specific variable set).
//! `clean_env` (git and the PATH lookup) passes only the home folder's variable (`HOME_VAR`: HOME, USERPROFILE on
//! Windows), PATH, LANG and CARGO_NET_OFFLINE, plus, when the parent has them, TMPDIR on unix or SystemRoot, TEMP, TMP
//! and the machine-wide session variables on Windows; PATH is the caller's PATH with the real home's .cargo/bin moved
//! to the front.
//! `cctao_env` (`cctao` and the report head's version lookups) is the same with the home folder's variable a folder
//! the test made, plus CARGO_HOME and RUSTUP_HOME, and on Windows LOCALAPPDATA and APPDATA under that folder.
//! `env_with` is `cctao_env` with a case's variables set over it.

use std::path::{Path, PathBuf};

use crate::home_var::HOME_VAR;

/// The variables `clean_env` passes on Windows when the parent has them: SystemRoot, TEMP and TMP, then the
/// machine-wide variables of a Windows session. The per-user folders are not among them.
const WINDOWS_SESSION: &[&str] = &[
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

/// The variables for one run. `path` replaces PATH whole (Done 4 runs with a PATH that lacks an engine).
pub fn clean_env(path: Option<&str>) -> Vec<(String, String)> {
    let home = std::env::var(HOME_VAR).unwrap_or_else(|_| panic!("{HOME_VAR} is set"));
    let path = match path {
        Some(p) => p.to_string(),
        None => default_path(Path::new(&home)),
    };
    let mut env = vec![
        (HOME_VAR.to_string(), home),
        ("PATH".to_string(), path),
        ("LANG".to_string(), "C".to_string()),
        // The throwaway crates have no dependencies, so clippy's cargo needs no network; offline, a fetch fails.
        ("CARGO_NET_OFFLINE".to_string(), "true".to_string()),
    ];
    // Each is passed only when the parent has it: on unix TMPDIR; on Windows SystemRoot, TEMP and TMP, and the
    // machine-wide variables a Windows session has (WINDOWS_SESSION), so the run sees a real session.
    let passed: &[&str] = if cfg!(windows) { WINDOWS_SESSION } else { &["TMPDIR"] };
    env.extend(passed.iter().filter_map(|var| std::env::var(var).ok().map(|value| (var.to_string(), value))));
    env
}

/// The variables for one run of `cctao`: `clean_env(path)` with the home folder's variable replaced by `home`, so
/// the run reads no real .config/cctao/config.toml and appends to no real .local/state/cctao/savings.jsonl and no
/// real telemetry file under .local/state/cctao/telemetry. PATH still comes from the real home (its .cargo/bin
/// first), and CARGO_HOME and RUSTUP_HOME are pinned to the real ones (the variable if set, else .cargo and .rustup of
/// the real home), so rustup's cargo and clippy still find their toolchain. Git run by `cctao` here reads no real
/// .gitconfig; `clean_env` keeps the real home for the fixture's own commits. It sets no CODETEAM_SESSION, so a run
/// with it appends no savings log line unless the caller adds the variable. On Windows it sets the session's per-user
/// app-data folders under `home`, LOCALAPPDATA to `home`\AppData\Local and APPDATA to `home`\AppData\Roaming, so a run
/// touches no real ones; neither folder need exist.
pub fn cctao_env(path: Option<&str>, home: &Path) -> Vec<(String, String)> {
    let real = PathBuf::from(std::env::var(HOME_VAR).unwrap_or_else(|_| panic!("{HOME_VAR} is set")));
    let pinned = |var: &str, dir: &str| std::env::var(var).unwrap_or_else(|_| real.join(dir).display().to_string());
    let cargo_home = pinned("CARGO_HOME", ".cargo");
    let rustup_home = pinned("RUSTUP_HOME", ".rustup");
    let mut env: Vec<(String, String)> = clean_env(path).into_iter().filter(|(k, _)| k != HOME_VAR).collect();
    env.push((HOME_VAR.to_string(), home.display().to_string()));
    env.push(("CARGO_HOME".to_string(), cargo_home));
    env.push(("RUSTUP_HOME".to_string(), rustup_home));
    // The session's per-user app-data folders, under `home` (Go's user cache folder is under LOCALAPPDATA on Windows).
    if cfg!(windows) {
        env.push(("LOCALAPPDATA".to_string(), home.join("AppData").join("Local").display().to_string()));
        env.push(("APPDATA".to_string(), home.join("AppData").join("Roaming").display().to_string()));
    }
    env
}

/// `cctao_env(path, home)` with each entry whose name `vars` gives dropped, then `vars` appended.
pub fn env_with(path: Option<&str>, home: &Path, vars: &[(String, String)]) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> =
        cctao_env(path, home).into_iter().filter(|(k, _)| !vars.iter().any(|(key, _)| key == k)).collect();
    env.extend(vars.iter().cloned());
    env
}

/// The parent's PATH with `home`'s .cargo/bin first and empty entries dropped.
fn default_path(home: &Path) -> String {
    let cargo_bin = home.join(".cargo").join("bin");
    let mut dirs: Vec<PathBuf> = std::env::var_os("PATH")
        .map(|path| std::env::split_paths(&path).filter(|d| !d.as_os_str().is_empty()).collect())
        .unwrap_or_default();
    // Other folders on PATH can hold a `cargo` wrapper; the real cargo goes first so clippy's build does not queue
    // behind the test run that started it.
    dirs.retain(|d| d != &cargo_bin);
    dirs.insert(0, cargo_bin);
    std::env::join_paths(dirs).expect("no PATH entry holds the separator").to_string_lossy().into_owned()
}
