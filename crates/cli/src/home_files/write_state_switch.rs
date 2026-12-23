use super::{config_path, ensure_folder, set_state_line};
use crate::metadata_refusal::metadata_refusal;
use crate::write_through_temp::write_through_temp;
use std::fs::{self, Metadata};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

const NEW_MODE: u32 = 0o644;

pub(crate) fn write_state_switch(files: &dyn ports::Files, home: &Path, on: bool) -> Result<PathBuf, (PathBuf, String)> {
    for folder in [home.join(".config"), home.join(".config").join("cctao")] {
        if let Err(error) = ensure_folder(&folder) {
            return Err((folder, error.to_string()));
        }
    }
    let path = config_path(home);
    write_config(files, &path, on).map_err(|why| (path.clone(), why))?;
    Ok(path)
}

fn write_config(files: &dyn ports::Files, path: &Path, on: bool) -> Result<(), String> {
    let (text, mode) = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => (format!("state = {on}\n"), Some(NEW_MODE)),
        Err(error) => return Err(error.to_string()),
        Ok(looked) => match metadata_refusal(&looked, false) {
            Some(why) => return Err(why.to_string()),
            None => (switched(path, on)?, kept_mode(&looked)),
        },
    };
    write_through_temp(files, path, text.as_bytes(), mode).map_err(|error| error.to_string())
}

fn switched(path: &Path, on: bool) -> Result<String, String> {
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    set_state_line(&String::from_utf8(bytes).map_err(|error| error.to_string())?, on)
}

#[cfg(unix)]
fn kept_mode(looked: &Metadata) -> Option<u32> {
    Some(std::os::unix::fs::PermissionsExt::mode(&looked.permissions()) & 0o7777)
}

#[cfg(not(unix))]
fn kept_mode(_looked: &Metadata) -> Option<u32> {
    None
}
