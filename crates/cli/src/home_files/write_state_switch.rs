use super::{config_path, ensure_folder, open_looked, set_state_line};
use crate::metadata_refusal::metadata_refusal;
use crate::write_through_temp::write_through_temp;
use std::fs;
use std::io::{ErrorKind, Read};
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
            None => switched(path, &looked, on)?,
        },
    };
    write_through_temp(files, path, text.as_bytes(), mode).map_err(|error| error.to_string())
}

pub(super) fn switched(path: &Path, looked: &fs::Metadata, on: bool) -> Result<(String, Option<u32>), String> {
    let mut file = open_looked(path, looked).map_err(|error| error.to_string())?;
    let mode = permission_bits(&file.metadata().map_err(|error| error.to_string())?);
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes).map_err(|error| error.to_string())?;
    let text = set_state_line(&String::from_utf8(bytes).map_err(|error| error.to_string())?, on)?;
    Ok((text, mode))
}

#[cfg(unix)]
fn permission_bits(metadata: &fs::Metadata) -> Option<u32> {
    Some(std::os::unix::fs::PermissionsExt::mode(&metadata.permissions()) & 0o777)
}

#[cfg(not(unix))]
fn permission_bits(_: &fs::Metadata) -> Option<u32> {
    None
}
