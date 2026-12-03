//! The environment acceptance runs git and the PATH lookup in, built from nothing (Done 6: no tool-specific variable
//! set). `clean_env` passes only the home folder's variable (`HOME_VAR`: HOME, USERPROFILE on Windows), PATH, LANG and
//! CARGO_NET_OFFLINE, plus, when the parent has them, TMPDIR on unix or SystemRoot, TEMP, TMP and the machine-wide
//! session variables on Windows; PATH is the caller's PATH with the real home's .cargo/bin moved to the front, unless
//! the caller gives one.

use std::path::{Path, PathBuf};

use engines::HOME_VAR;

/// The variables `clean_env` passes on Windows when the parent has them: SystemRoot, TEMP and TMP, then the
/// machine-wide variables of a Windows session. TEMP and TMP pass from the parent unchanged: they are scratch space,
/// not where cctao or an engine keeps a user's own files, so the per-user variables a test replaces are USERPROFILE,
/// APPDATA and LOCALAPPDATA alone (`cctao_env` sets them under the test's home), and a child's `std::env::temp_dir()`,
/// which reads TMP and TEMP on Windows, is the parent's (SPEC-platforms, The home folder).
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
    // Each is passed only when the parent has it: on unix TMPDIR; on Windows SystemRoot, TEMP and TMP (the parent's
    // temporary folders, scratch space a test does not replace), and the machine-wide variables a Windows session has
    // (WINDOWS_SESSION), so the run sees a real session.
    let passed: &[&str] = if cfg!(windows) { WINDOWS_SESSION } else { &["TMPDIR"] };
    env.extend(passed.iter().filter_map(|var| std::env::var(var).ok().map(|value| (var.to_string(), value))));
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
