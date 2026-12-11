//! `ruff_settings_verdict`: ask ruff whether it reads a project's ruff settings file.

use super::{stop_text, SettingsVerdict};
use crate::check_host::check_host;
use crate::host::Host;
use crate::ran::ran;
use procio::Cmd;
use std::cell::Cell;
use std::ffi::OsString;
use std::path::{Path, PathBuf};

/// Ruff's verdict on `settings`, run through the production host (`procio::run`).
pub fn ruff_settings_verdict(settings: &Path) -> SettingsVerdict {
    ruff_settings_verdict_with(settings, &check_host(None, &Cell::new(None)))
}

/// Ruff's verdict on `settings`, run through `host`: `ruff check --show-settings --no-cache --config=<settings> .`
/// in the settings file's folder (`.` when it has none). `--show-settings` makes ruff load the settings and print
/// them without checking any file, so the exit code is the verdict on the settings alone: 0 is `Accepted` (proof v1);
/// any other is `Rejected` with ruff's stderr, trimmed, or its stdout trimmed when stderr is empty (ruff 0.17.4 exits
/// 2 with `ruff failed` and `Cause: Failed to load configuration ...` on stderr, proof v2). The settings path is
/// joined to `--config=` so a path beginning with `-` is read as the value. A run that stops before ruff answers
/// (`ran`'s `Stop`) is `NotRun` with the stop's text: procio's one-line error for a program that could not start or
/// timed out, `not_on_path_why` for one not found.
pub(crate) fn ruff_settings_verdict_with(settings: &Path, host: &Host) -> SettingsVerdict {
    let mut config = OsString::from("--config=");
    config.push(settings);
    let folder = settings.parent().filter(|parent| !parent.as_os_str().is_empty()).unwrap_or(Path::new("."));
    let cmd = Cmd {
        args: vec!["check".into(), "--show-settings".into(), "--no-cache".into(), config, ".".into()],
        cwd: Some(PathBuf::from(folder)),
        ..Cmd::new("ruff")
    };
    match ran(&cmd, host) {
        Ok(output) if output.code == Some(0) => SettingsVerdict::Accepted,
        Ok(output) => {
            let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
            let why = if stderr.is_empty() { String::from_utf8_lossy(&output.stdout).trim().to_string() } else { stderr };
            SettingsVerdict::Rejected(why)
        }
        Err(stop) => SettingsVerdict::NotRun(stop_text(stop)),
    }
}
