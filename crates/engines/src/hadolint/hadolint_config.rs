//! `hadolint_config`: the config file cctao pins for a hadolint run in a folder.

use std::path::{Path, PathBuf};

pub(crate) fn hadolint_config(folder: &Path, config: Option<&str>, exists: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    if let Some(config) = config {
        return Some(crate::joined_unless_rooted::joined_unless_rooted(folder, config));
    }
    [".hadolint.yaml", ".hadolint.yml"].into_iter().map(|name| folder.join(name)).find(|path| exists(path))
}
