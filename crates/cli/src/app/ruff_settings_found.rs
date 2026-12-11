//! `RuffSettingsFound`: the project's ruff settings file the import's search found, as read.

use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct RuffSettingsFound {
    pub(crate) file: PathBuf,
    pub(crate) pyproject: bool,
    pub(crate) text: String,
    pub(crate) settings: toml::Table,
    pub(crate) up: usize,
}
