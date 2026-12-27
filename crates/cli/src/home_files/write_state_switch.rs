use super::{config_path, ensure_folder, follow_file, make_folders, open_looked, set_state_line};
use crate::metadata_refusal::metadata_refusal;
use crate::refusal_overrides::RefusalOverrides;
use crate::write_through_temp::write_through_temp;
use rules::HomeSetting;
use std::fs;
use std::io::{ErrorKind, Read};
use std::path::{Path, PathBuf};

const NEW_MODE: u32 = 0o644;

pub(crate) fn write_state_switch(
    files: &dyn ports::Files,
    home: &Path,
    on: bool,
    overrides: &RefusalOverrides,
) -> Result<PathBuf, (PathBuf, String)> {
    let path = if overrides.has(HomeSetting::ConfigThroughLink) {
        let folder = make_folders(home, &[".config", "cctao"])?;
        let entry = folder.join("config.toml");
        follow_file(&entry).map_err(|why| (entry, why))?
    } else {
        for folder in [home.join(".config"), home.join(".config").join("cctao")] {
            ensure_folder(&folder, Some(HomeSetting::ConfigThroughLink)).map_err(|e| (folder, e.to_string()))?;
        }
        config_path(home)
    };
    write_config(files, &path, on).map_err(|why| (path.clone(), why))?;
    Ok(path)
}

fn write_config(files: &dyn ports::Files, path: &Path, on: bool) -> Result<(), String> {
    let (text, mode) = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => (format!("state = {on}\n"), Some(NEW_MODE)),
        Err(error) => return Err(error.to_string()),
        Ok(looked) => match metadata_refusal(&looked, false) {
            Some(why) => return Err(why.with_setting(HomeSetting::ConfigThroughLink)),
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
