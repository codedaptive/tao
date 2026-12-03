//! `repo_config`: the repository's own PHPStan config, which the run's wrapper config includes.

use crate::strip_verbatim_disk::strip_verbatim_disk;
use std::path::{Path, PathBuf};

/// The config files PHPStan itself discovers in its working folder when given none, in its order (PHPStan 2.3.7's
/// `findDiscoverableConfigFile`).
const CONFIG_NAMES: [&str; 6] =
    [".phpstan.neon", "phpstan.neon", ".phpstan.neon.dist", "phpstan.neon.dist", ".phpstan.dist.neon", "phpstan.dist.neon"];

/// `folder.join(rule_config)` when the rule names a config, whether or not it exists: a missing one is reported by
/// PHPStan in its own words and the rule fails with them. Otherwise the first of `CONFIG_NAMES` in `folder` that
/// `exists`; None when none does. `folder` is taken in plain disk form (`strip_verbatim_disk`): on Windows the
/// canonical folder is verbatim (`\\?\C:\...`), and PHPStan cannot read a file by that form ("Could not read file");
/// an absolute Unix folder starts with `/` and is taken as it is.
pub(crate) fn repo_config(rule_config: Option<&str>, folder: &Path, exists: &dyn Fn(&Path) -> bool) -> Option<PathBuf> {
    let folder = strip_verbatim_disk(folder);
    if let Some(config) = rule_config {
        return Some(folder.join(config));
    }
    CONFIG_NAMES.iter().map(|name| folder.join(name)).find(|path| exists(path))
}
