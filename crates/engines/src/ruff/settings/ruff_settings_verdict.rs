//! `ruff_settings_verdict`: ask ruff whether it reads a project's ruff settings file.

use super::{ruff_settings_verdict_with, SettingsVerdict};
use crate::check_host::check_host;
use std::cell::Cell;
use std::path::Path;

/// Ruff's verdict on `settings`, run through the production host (`procio::run`).
pub fn ruff_settings_verdict(settings: &Path) -> SettingsVerdict {
    ruff_settings_verdict_with(settings, &check_host(None, &Cell::new(None), &Default::default()))
}
