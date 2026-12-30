use super::config_trust::config_trust;
use super::overrides_of::overrides_of;
use crate::home_files::{read_user_config, select_user_config, ConfigSelection, UserConfig};
use std::io::Write;
use std::path::{Path, PathBuf};

pub(crate) fn read_overrides(
    files: &dyn ports::Files,
    home: Option<&Path>,
    repos: &[PathBuf],
    err: &mut dyn Write,
) -> (Option<ConfigSelection>, Result<UserConfig, String>) {
    let selection = select_user_config(home);
    let config = read_user_config(selection.as_ref());
    let (Some(selected), Ok(_)) = (&selection, &config) else {
        return (selection, config);
    };
    let untrusted = config_trust(files, &selected.path, repos);
    let trusted = untrusted.is_none();
    let _ = overrides_of(&config, &selected.path, untrusted, err);
    (selection, if trusted { config } else { Ok(UserConfig::default()) })
}
