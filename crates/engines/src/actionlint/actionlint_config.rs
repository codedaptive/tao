use std::path::{Path, PathBuf};

const CONFIG_NAMES: [&str; 2] = ["actionlint.yaml", "actionlint.yml"];

pub(crate) fn actionlint_config(
    rule_config: Option<&str>,
    folder: &Path,
    top: &Path,
    exists: &dyn Fn(&Path) -> bool,
) -> Option<PathBuf> {
    if let Some(config) = rule_config {
        return Some(crate::joined_unless_rooted::joined_unless_rooted(folder, config));
    }
    CONFIG_NAMES.iter().map(|name| top.join(".github").join(name)).find(|path| exists(path))
}
