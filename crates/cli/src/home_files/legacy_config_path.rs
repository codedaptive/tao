use std::path::{Path, PathBuf};

pub(crate) fn legacy_config_path(home: &Path) -> PathBuf {
    home.join(".config").join("cctao").join("config.toml")
}
