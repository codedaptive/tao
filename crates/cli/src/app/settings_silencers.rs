//! `settings_silencers`: engines' settings-silenced entries as the report's settings silencers.

use engines::ruff::{SettingsSilenced, SilencerSource};
use report::{SettingsSilencer, SettingsSource};

/// Every entry of `entries`, in order, a watch rule's included (report applies the watch split), each field carried:
/// the source as the same side, the file as its display text, the setting, entry, rule and count as given.
pub(crate) fn settings_silencers(entries: Vec<SettingsSilenced>) -> Vec<SettingsSilencer> {
    entries
        .into_iter()
        .map(|entry| SettingsSilencer {
            source: match entry.source {
                SilencerSource::Project => SettingsSource::Project,
                SilencerSource::Tao => SettingsSource::Tao,
            },
            file: entry.file.display().to_string(),
            setting: entry.setting,
            entry: entry.entry,
            rule: entry.rule,
            silenced: entry.silenced,
        })
        .collect()
}
