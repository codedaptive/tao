//! `write_state_switch`: `state = true|false` written into the user's config file under the home folder.
//! No sibling unit test: it writes the disk; app/integration/state_switch_tests.rs covers it.

use super::{config_path, ensure_folder, set_state_line};
use crate::metadata_refusal::metadata_refusal;
use crate::write_through_temp::write_through_temp;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// The mode a new config ends with on unix: the user's own file, read by cctao, so 0o644.
const NEW_MODE: u32 = 0o644;

/// Sets `state` to `on` in `<home>/.config/cctao/config.toml` and returns that path. `.config` and `.config/cctao` are
/// looked at in turn with `ensure_folder`: one missing is made, and a symbolic link, on Windows any reparse point, or
/// anything not a folder is refused. The file is then looked at with `symlink_metadata`, so a link there is not
/// followed: a missing file becomes the one line `state = true|false` with mode 0o644; a symbolic link, on Windows any
/// reparse point, or anything not a regular file (`metadata_refusal`) is refused with that why (`is a symbolic link`),
/// never read or written; a regular file is read, must be UTF-8, has `set_state_line` applied and keeps its mode
/// (off unix no mode is set). The text is written with `write_through_temp`, renamed over the path: a link
/// swapped in after the look is replaced, not written through, and a failed write leaves the config as it was.
/// `Err((path, why))` names where it stopped: the folder, when `.config` or `.config/cctao` is refused or cannot be
/// made; else the config, when the file is refused, cannot be looked at or read, is not UTF-8, `set_state_line`
/// refuses it, or the write fails.
pub(crate) fn write_state_switch(home: &Path, on: bool) -> Result<PathBuf, (PathBuf, String)> {
    for folder in [home.join(".config"), home.join(".config").join("cctao")] {
        if let Err(error) = ensure_folder(&folder) {
            return Err((folder, error.to_string()));
        }
    }
    let path = config_path(home);
    write_config(&path, on).map_err(|why| (path.clone(), why))?;
    Ok(path)
}

/// Writes `state = on` into the config at `path`, as `write_state_switch` says; `Err(why)` when it cannot.
fn write_config(path: &Path, on: bool) -> Result<(), String> {
    let (text, mode) = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => (format!("state = {on}\n"), NEW_MODE),
        Err(error) => return Err(error.to_string()),
        Ok(looked) => match metadata_refusal(&looked, false) {
            Some(why) => return Err(why.to_string()),
            None => (switched(path, on)?, kept_mode(&looked)),
        },
    };
    write_through_temp(path, &mut text.as_bytes(), mode).map_err(|error| error.to_string())
}

/// The config at `path` with `state` set to `on`.
fn switched(path: &Path, on: bool) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    set_state_line(&String::from_utf8(bytes).map_err(|error| error.to_string())?, on)
}

/// The mode of the config looked at, so the switch keeps it.
#[cfg(unix)]
fn kept_mode(looked: &Metadata) -> u32 {
    std::os::unix::fs::PermissionsExt::mode(&looked.permissions()) & 0o7777
}

/// Off unix `write_through_temp` sets no mode, so any value does.
#[cfg(not(unix))]
fn kept_mode(_looked: &Metadata) -> u32 {
    NEW_MODE
}
