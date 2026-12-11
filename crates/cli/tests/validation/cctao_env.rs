//! The environment acceptance runs `cctao` and the report head's version lookups in: `clean_env` with the home
//! folder's variable a folder the test made, plus CARGO_HOME and RUSTUP_HOME, and on Windows LOCALAPPDATA and APPDATA
//! under that folder.

use std::path::{Path, PathBuf};

use engines::HOME_VAR;

use crate::clean_env::clean_env;

/// The variables for one run of `cctao`: `clean_env(path)` with the home folder's variable replaced by `home`, so
/// the run reads no real .config/cctao/config.toml and appends to no real .local/state/cctao/savings.jsonl and no
/// real telemetry file under .local/state/cctao/telemetry. PATH, unless `path` is given, still comes from the real
/// home (its .cargo/bin first), and CARGO_HOME and RUSTUP_HOME are pinned to the real ones (the variable if set,
/// else .cargo and .rustup of the real home), so rustup's cargo and clippy still find their toolchain. Git run by
/// `cctao` here reads no real .gitconfig; `clean_env` keeps the real home for the fixture's own commits. It sets no
/// CCTAO_SESSION, CODETEAM_SESSION or CCTAO_TOKENS_SAVED (the run gets only the variables given), so a run with it has
/// no session and the tokens-saved line off unless the caller adds one. On Windows it
/// sets LOCALAPPDATA to `home`\AppData\Local and APPDATA to `home`\AppData\Roaming, so a program that reads these
/// variables finds its app-data folders under the test home; `TempHome::new` makes the two app-data folders on
/// Windows. TEMP and TMP still name the parent's temporary folders (`clean_env` says why).
pub fn cctao_env(path: Option<&str>, home: &Path) -> Vec<(String, String)> {
    let real = PathBuf::from(std::env::var(HOME_VAR).unwrap_or_else(|_| panic!("{HOME_VAR} is set")));
    let pinned = |var: &str, dir: &str| std::env::var(var).unwrap_or_else(|_| real.join(dir).display().to_string());
    let cargo_home = pinned("CARGO_HOME", ".cargo");
    let rustup_home = pinned("RUSTUP_HOME", ".rustup");
    let mut env: Vec<(String, String)> = clean_env(path).into_iter().filter(|(k, _)| k != HOME_VAR).collect();
    env.push((HOME_VAR.to_string(), home.display().to_string()));
    env.push(("CARGO_HOME".to_string(), cargo_home));
    env.push(("RUSTUP_HOME".to_string(), rustup_home));
    // The session's per-user app-data folders, under `home` (Go's os.UserCacheDir returns %LocalAppData% on Windows,
    // as its documentation says).
    if cfg!(windows) {
        env.push(("LOCALAPPDATA".to_string(), home.join("AppData").join("Local").display().to_string()));
        env.push(("APPDATA".to_string(), home.join("AppData").join("Roaming").display().to_string()));
    }
    env
}
