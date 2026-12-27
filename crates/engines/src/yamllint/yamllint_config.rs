//! `yamllint_config`: the repository's own yamllint config, which the config cctao hands yamllint extends.

use std::path::{Path, PathBuf};

/// The config files yamllint itself discovers in a folder when given none, in its order (yamllint 1.38.0's
/// `find_project_config_filepath`).
const CONFIG_NAMES: [&str; 3] = [".yamllint", ".yamllint.yaml", ".yamllint.yml"];

pub(crate) fn yamllint_config(
    rule_config: Option<&str>,
    folder: &Path,
    top: &Path,
    exists: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    if let Some(config) = rule_config {
        return Some(crate::joined_unless_rooted::joined_unless_rooted(folder, config));
    }
    folder
        .ancestors()
        .take_while(|dir| dir.starts_with(top))
        .flat_map(|dir| CONFIG_NAMES.iter().map(move |name| dir.join(name)))
        .find(|path| exists(path))
}
