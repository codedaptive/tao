use crate::folded::folded;
use rules::Rule;
use std::path::{Path, PathBuf};

pub(crate) fn rule_settings_file(rule: &Rule, folder: &Path, found: Option<&Path>) -> Option<PathBuf> {
    rule.config.as_deref().map(|config| folded(&folder.join(config))).or_else(|| found.map(Path::to_path_buf))
}
