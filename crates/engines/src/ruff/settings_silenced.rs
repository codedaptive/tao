//! `SettingsSilenced`: one entry of a check's `settings_silenced` list. A type with no behaviour of its own:
//! `silenced_of`'s tests prove what it holds.

use super::SilencerSource;
use std::path::PathBuf;

/// One silencer entry and one rule whose findings it took out (SPEC-engine-settings `settings_silenced`), made only
/// when it took out at least one.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SettingsSilenced {
    /// Which side wrote the entry.
    pub source: SilencerSource,
    /// The settings file that holds it: the project's file that wrote it, or the rule file for Tao's.
    pub file: PathBuf,
    /// Its key as written (`lint.ignore`, `extend-ignore`, `lint.per-file-ignores`; Tao's `ignore` or
    /// `per_file_ignores`).
    pub setting: String,
    /// The entry: an ignore-type entry's selector, or a per-file entry's glob.
    pub entry: String,
    /// The id of the rule whose findings it took out.
    pub rule: String,
    /// How many findings of that rule it took out.
    pub silenced: usize,
}
