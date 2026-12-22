// codechi:test rit
//! Tests for settings_silencers.rs: every field of every entry carried, both sources, a watch rule's entry kept.

use super::settings_silencers::settings_silencers;
use engines::ruff::{SettingsSilenced, SilencerSource};
use report::{SettingsSilencer, SettingsSource};
use std::path::PathBuf;

#[test]
fn settings_silencers_rows() {
    let rows: Vec<(SettingsSilenced, SettingsSilencer)> = vec![
        (
            SettingsSilenced {
                source: SilencerSource::Project,
                file: PathBuf::from("/repo/pyproject.toml"),
                setting: "lint.ignore".to_string(),
                entry: "E501".to_string(),
                rule: "ruff-project".to_string(),
                silenced: 3,
            },
            SettingsSilencer {
                source: SettingsSource::Project,
                file: "/repo/pyproject.toml".to_string(),
                setting: "lint.ignore".to_string(),
                entry: "E501".to_string(),
                rule: "ruff-project".to_string(),
                silenced: 3,
            },
        ),
        (
            SettingsSilenced {
                source: SilencerSource::Tao,
                file: PathBuf::from("/repo/tao.toml"),
                setting: "per_file_ignores".to_string(),
                entry: "tests/*.py".to_string(),
                rule: "watched".to_string(),
                silenced: 1,
            },
            SettingsSilencer {
                source: SettingsSource::Tao,
                file: "/repo/tao.toml".to_string(),
                setting: "per_file_ignores".to_string(),
                entry: "tests/*.py".to_string(),
                rule: "watched".to_string(),
                silenced: 1,
            },
        ),
    ];
    let (given, expected): (Vec<_>, Vec<_>) = rows.into_iter().unzip();
    assert_eq!(settings_silencers(given), expected);
}
