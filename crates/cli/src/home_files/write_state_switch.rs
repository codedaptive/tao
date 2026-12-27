use super::{config_path, follow_file, follow_folders, open_looked, refusal, set_state_line};
use crate::look_why::LookWhy;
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
        let folder = follow_folders(home, &[".config", "cctao"], true)?
            .ok_or_else(|| (home.join(".config").join("cctao"), ErrorKind::NotFound.to_string()))?;
        let entry = folder.join("config.toml");
        follow_file(&entry).map_err(|why| (entry, why))?
    } else {
        for folder in [home.join(".config"), home.join(".config").join("cctao")] {
            ensure_config_folder(&folder).map_err(|why| (folder, why))?;
        }
        config_path(home)
    };
    write_config(files, &path, on).map_err(|why| (path.clone(), why))?;
    Ok(path)
}

fn ensure_config_folder(folder: &Path) -> Result<(), String> {
    let looked = match fs::symlink_metadata(folder) {
        Ok(looked) => looked,
        Err(e) if e.kind() == ErrorKind::NotFound => return fs::create_dir(folder).map_err(|e| e.to_string()),
        Err(e) => return Err(e.to_string()),
    };
    match metadata_refusal(&looked, true) {
        None => Ok(()),
        Some(LookWhy::SymbolicLink | LookWhy::ReparsePoint) => {
            Err(format!("{} (override: {})", refusal(folder), HomeSetting::ConfigThroughLink.name()))
        }
        Some(_) => Err(refusal(folder).to_string()),
    }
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
