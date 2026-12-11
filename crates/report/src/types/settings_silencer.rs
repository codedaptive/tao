//! `SettingsSilencer`: one engine settings entry and how many findings it took out.

use crate::SettingsSource;
use serde::Serialize;

/// One silencer entry of an engine's settings that took findings out of the run (SPEC-engine-settings, "What the
/// settings silenced is counted"). The caller fills it from the engine's run; serialized with its fields in this order.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SettingsSilencer {
    /// Whose settings file the entry is in.
    pub source: SettingsSource,
    /// The settings file, as the caller names it.
    pub file: String,
    /// The settings key the entry sits under.
    pub setting: String,
    /// The entry itself: a glob or a selector.
    pub entry: String,
    /// The id of the rule whose findings the entry took out.
    pub rule: String,
    /// How many findings the entry took out.
    pub silenced: usize,
}
