//! `rule_settings_file`: the settings file a ruff rule's run passes by `--config`, chosen from what the caller found.

use rules::Rule;
use std::path::{Path, PathBuf};

/// The settings file S that `rule`'s run reads: its `config` joined to `folder` (the rule file's canonical folder)
/// when set, else `found` (the file `ruff_settings_file` found for `folder`), else None, and the run is `--isolated`.
/// It reads nothing.
pub(crate) fn rule_settings_file(rule: &Rule, folder: &Path, found: Option<&Path>) -> Option<PathBuf> {
    rule.config.as_deref().map(|config| folder.join(config)).or_else(|| found.map(Path::to_path_buf))
}
