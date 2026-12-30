use super::{config_path, legacy_config_path, reach_folder, ConfigSelection, ConfigSource};
use std::fs;
use std::io::ErrorKind;
use std::path::{Path, PathBuf};

pub(crate) fn select_user_config(home: Option<&Path>) -> Option<ConfigSelection> {
    let home = home.filter(|home| home.is_absolute())?;
    let file = config_path(home);
    let path = file.path().to_path_buf();
    Some(match file.exists() {
        Ok(true) => ConfigSelection { path, source: Ok(ConfigSource::Canonical(file)) },
        Ok(false) => without_canonical(legacy_config_path(home), path),
        Err(error) => ConfigSelection { path, source: Err(error.to_string()) },
    })
}

fn without_canonical(legacy: PathBuf, canonical: PathBuf) -> ConfigSelection {
    let parents = match fs::symlink_metadata(&legacy) {
        Ok(_) => return ConfigSelection { path: legacy, source: Ok(ConfigSource::Legacy) },
        Err(error) if error.kind() == ErrorKind::NotFound => legacy
            .ancestors()
            .skip(1)
            .take(2)
            .try_for_each(|folder| reach_folder(folder.to_path_buf()).map(drop))
            .map_err(|(_, why)| format!("a parent folder {why}")),
        Err(error) => Err(error.to_string()),
    };
    match parents {
        Ok(()) => ConfigSelection { path: canonical, source: Ok(ConfigSource::Missing) },
        Err(why) => ConfigSelection { path: legacy, source: Err(why) },
    }
}
