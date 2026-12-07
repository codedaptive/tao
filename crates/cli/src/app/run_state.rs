//! `run_state`: `cctao state`, `cctao state --json`, `cctao state off` and `cctao state on`.
//! It touches the disk, so it has no unit test: app/integration/state_switch_tests.rs covers `off` and `on` on a temporary
//! home folder.

use super::gather_state::gather_state;
use super::write_usage_error::write_usage_error;
use crate::args::StateArgs;
use crate::home_files::{config_path, write_state_switch};
use crate::output::{state_json, state_text};
use crate::{InstallPaths, UsageError};
use engines::HOME_VAR;
use std::io::Write;
use std::path::Path;

/// Runs `args` against `home` (None or empty: no home folder) and returns the exit code. `Show` prints what
/// `gather_state` finds, as `state_text` or, with `json`, as `state_json` on one line; it writes nothing and is 0,
/// with no home folder too. `Set` writes `state = false|true` in the config with `write_state_switch` and prints
/// `recording off: cctao check writes nothing under <state folder>` or `recording on`, 0. With no home folder, or when
/// the config cannot be set (the file is left as it was), it is a usage error on `err`, 2: `cannot set state in
/// <config>: <why>`, and the fix `fix or remove <path>` names the path `write_state_switch` stopped at, the folder
/// `.config` or `.config/cctao` when that was refused or not made, else the config. Write errors are ignored: a closed
/// pipe is not cctao's failure.
pub(crate) fn run_state(args: &StateArgs, home: Option<&Path>, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    let home = home.filter(|home| !home.as_os_str().is_empty());
    match *args {
        StateArgs::Show { json: false } => {
            let _ = out.write_all(state_text(&gather_state(home)).as_bytes());
            0
        }
        StateArgs::Show { json: true } => {
            let _ = writeln!(out, "{}", state_json(&gather_state(home)));
            0
        }
        StateArgs::Set { on } => match home {
            Some(home) => set_recording(home, on, out, err),
            None => usage_error(
                err,
                format!("{HOME_VAR} is not set"),
                format!("Set {HOME_VAR} to your home folder, then run the command again."),
            ),
        },
    }
}

/// Sets recording in `home`'s config and says what it set; when it cannot, a usage error naming the config and, in
/// its fix, the path `write_state_switch` stopped at.
fn set_recording(home: &Path, on: bool, out: &mut dyn Write, err: &mut dyn Write) -> u8 {
    if let Err((stopped_at, why)) = write_state_switch(home, on) {
        return usage_error(
            err,
            format!("cannot set state in {}: {why}", config_path(home).display()),
            format!("fix or remove {}", stopped_at.display()),
        );
    }
    let _ = if on {
        writeln!(out, "recording on")
    } else {
        let state_folder = InstallPaths::under(home).state_dir;
        writeln!(out, "recording off: cctao check writes nothing under {}", state_folder.display())
    };
    0
}

/// `write_usage_error` of `what` and `fix`; 2.
fn usage_error(err: &mut dyn Write, what: String, fix: String) -> u8 {
    write_usage_error(err, &UsageError { what, fix });
    2
}
