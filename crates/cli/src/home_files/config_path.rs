//! `config_path`: where the user's config file is under the home folder.

use std::path::{Path, PathBuf};

/// `<home>/.config/cctao/config.toml`, joined one name at a time so the separators are the platform's.
pub(crate) fn config_path(home: &Path) -> PathBuf {
    home.join(".config").join("cctao").join("config.toml")
}
