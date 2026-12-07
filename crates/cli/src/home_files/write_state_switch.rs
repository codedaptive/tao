//! `write_state_switch`: `state = true|false` written into the user's config file under the home folder.
//! No sibling ZUT: it writes the disk; app/integration/state_switch_tests.rs covers it.

use super::{config_path, set_state_line};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

/// Sets `state` to `on` in `<home>/.config/cctao/config.toml` and returns that path. Makes the folder when missing;
/// a missing file is written as the one line `state = true|false`. A file there is read as the user's own (a link
/// followed), `set_state_line` applied, and written back whole. `Err(why)` when the folder cannot be made, the file
/// cannot be read or is not UTF-8, `set_state_line` refuses it, or the write fails; a file left unread or refused is
/// not written.
pub(crate) fn write_state_switch(home: &Path, on: bool) -> Result<PathBuf, String> {
    let path = config_path(home);
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder).map_err(|error| error.to_string())?;
    }
    let text = match fs::read(&path) {
        Err(error) if error.kind() == ErrorKind::NotFound => format!("state = {on}\n"),
        Err(error) => return Err(error.to_string()),
        Ok(bytes) => set_state_line(&String::from_utf8(bytes).map_err(|error| error.to_string())?, on)?,
    };
    fs::write(&path, text).map_err(|error| error.to_string())?;
    Ok(path)
}
