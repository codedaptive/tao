//! `SettingsSource`: whose settings file a settings silencer came from.

use serde::Serialize;

/// Whose settings file a settings silencer came from: the project's own engine settings, or the settings tao writes
/// from its rule file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SettingsSource {
    Project,
    Tao,
}
