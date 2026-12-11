//! `RuffSettingsParts`: the project's ruff settings split into selectors, silencers and the rest.
//! Covered by split_ruff_settings_tests.rs (what split_ruff_settings returns).

use std::collections::BTreeMap;

/// The project's ruff settings as `split_ruff_settings` splits them (SPEC-engine-settings, The project's ruff
/// settings). Each list keeps first-seen order with no duplicates.
#[derive(Debug, Clone, Default, PartialEq)]
pub(crate) struct RuffSettingsParts {
    /// `select` and `extend-select`, then `lint.select` and `lint.extend-select`.
    pub(crate) selectors: Vec<String>,
    /// `ignore` and `extend-ignore`, then the same two under `lint`.
    pub(crate) ignore: Vec<String>,
    /// Glob to codes, from `per-file-ignores` and `extend-per-file-ignores`, then the same two under `lint`, merged
    /// per glob.
    pub(crate) per_file_ignores: BTreeMap<String, Vec<String>>,
    /// Every other key as written; `lint` holds its other keys, and is kept only when any are left.
    pub(crate) others: toml::Table,
}
