use super::config_trust::config_trust;
use super::overrides_of::overrides_of;
use crate::home_files::{config_path, UserConfig};
use crate::refusal_overrides::RefusalOverrides;
use std::io::Write;
use std::path::{Path, PathBuf};

pub(crate) fn read_overrides(
    files: &dyn ports::Files,
    home: Option<&Path>,
    config: &Result<UserConfig, String>,
    repos: &[PathBuf],
    err: &mut dyn Write,
) -> Result<RefusalOverrides, String> {
    let Some(home) = home.filter(|home| home.is_absolute()) else {
        return Ok(RefusalOverrides::default());
    };
    let file = config_path(home);
    overrides_of(config, &file, config_trust(files, &file, repos), err)
}
