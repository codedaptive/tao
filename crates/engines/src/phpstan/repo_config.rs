//! `repo_config`: the repository's own PHPStan config, which the run's wrapper config includes.

use program_path::strip_verbatim_disk;
use std::path::{Path, PathBuf};

/// The config files PHPStan itself discovers in its working folder when given none, in its order (PHPStan 2.3.7's
/// `findDiscoverableConfigFile`).
const CONFIG_NAMES: [&str; 6] =
    [".phpstan.neon", "phpstan.neon", ".phpstan.neon.dist", "phpstan.neon.dist", ".phpstan.dist.neon", "phpstan.dist.neon"];

pub(crate) fn repo_config(rule_config: Option<&str>, folder: &Path, exists: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    let folder = strip_verbatim_disk(folder);
    if let Some(config) = rule_config {
        return Some(crate::joined_unless_rooted::joined_unless_rooted(&folder, config));
    }
    CONFIG_NAMES.iter().map(|name| folder.join(name)).find(|path| exists(path))
}
