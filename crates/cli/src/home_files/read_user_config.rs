//! `read_user_config`: the user's config, read from `~/.config/cctao/config.toml`.
//! Its disk reads are covered by integration/read_user_config_tests.rs; read_user_config_tests.rs covers no home.

use super::{config_path, parse_user_config, UserConfig};
use std::io::ErrorKind;
use std::path::Path;

/// The config under `home` (`config_path`), read as the user's own file: a link there is followed (the switch,
/// `write_state_switch`, refuses one and never writes through it). The defaults when
/// there is no home folder (None or empty) or no file; `Err(why)`, one line, when the file cannot be read, is not
/// UTF-8 or does not parse (`parse_user_config`). Prints nothing and writes nothing.
pub(crate) fn read_user_config(home: Option<&Path>) -> Result<UserConfig, String> {
    let Some(home) = home.filter(|home| !home.as_os_str().is_empty()) else {
        return Ok(UserConfig::default());
    };
    let bytes = match std::fs::read(config_path(home)) {
        Err(error) if error.kind() == ErrorKind::NotFound => return Ok(UserConfig::default()),
        Err(error) => return Err(error.to_string()),
        Ok(bytes) => bytes,
    };
    parse_user_config(&String::from_utf8(bytes).map_err(|error| error.to_string())?)
}
