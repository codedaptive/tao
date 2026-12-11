//! `RUFF_SETTINGS_NAMES`: ruff's settings file names in the order ruff tries them in one folder, read by the search
//! (`ruff_settings_search`), the import (`find_ruff_settings`) and the restore checks (`check_restore`,
//! `restore_facts_of`).

/// ruff's settings file names in the order the search tries them in one folder.
pub(crate) const RUFF_SETTINGS_NAMES: [&str; 3] = [".ruff.toml", "ruff.toml", "pyproject.toml"];
