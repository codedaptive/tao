use super::{ensure_folder, follow_file, make_folders, open_looked, set_state_line, ConfigSelection, ConfigSource};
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
    selection: &ConfigSelection,
    on: bool,
    overrides: &RefusalOverrides,
) -> Result<PathBuf, (PathBuf, String)> {
    let path = writable_path(home, &selection.path, overrides)?;
    write_config(files, &path, &selection.source, on).map_err(|why| (path.clone(), why))?;
    Ok(path)
}

fn writable_path(home: &Path, selected: &Path, overrides: &RefusalOverrides) -> Result<PathBuf, (PathBuf, String)> {
    let mut folders: Vec<&Path> = selected.ancestors().skip(1).take_while(|folder| *folder != home).collect();
    folders.reverse();
    if overrides.has(HomeSetting::ConfigThroughLink) {
        let names: Vec<&str> = folders.iter().filter_map(|folder| folder.file_name()?.to_str()).collect();
        let mut entry = make_folders(home, &names)?;
        entry.extend(selected.file_name());
        return follow_file(&entry).map_err(|why| (entry, why));
    }
    for folder in folders {
        ensure_folder(folder, Some(HomeSetting::ConfigThroughLink))
            .map_err(|e| (folder.to_path_buf(), e.to_string()))?;
    }
    Ok(selected.to_path_buf())
}

fn write_config(
    files: &dyn ports::Files,
    path: &Path,
    source: &Result<ConfigSource, String>,
    on: bool,
) -> Result<(), String> {
    let found = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == ErrorKind::NotFound => None,
        Err(error) => return Err(error.to_string()),
        Ok(looked) => match metadata_refusal(&looked, false) {
            Some(why) => return Err(why.with_setting(HomeSetting::ConfigThroughLink)),
            None => Some(looked),
        },
    };
    let (text, mode) = match (found, source.as_ref().map_err(String::clone)?) {
        (Some(looked), _) => switched(path, &looked, on)?,
        (None, ConfigSource::Missing) => (format!("state = {on}\n"), Some(NEW_MODE)),
        (None, _) => return Err("the selected file is gone".to_string()),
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
