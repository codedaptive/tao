//! `ProjectSettings`: what Tao reads from a project's ruff settings.

use super::Silencer;
use std::path::PathBuf;

/// A project's ruff settings as `project_settings_of` reads them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProjectSettings {
    /// The settings file ruff uses.
    pub(crate) path: PathBuf,
    /// `path`, then each file its `extend` names, in order.
    pub(crate) chain: Vec<PathBuf>,
    /// The project's explicit selectors, P; empty when the chain selects nothing.
    pub(crate) selectors: Vec<String>,
    /// The project's silencer entries.
    pub(crate) silencers: Vec<Silencer>,
}
