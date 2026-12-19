// codechi:test zut
//! The exact JSON shape of a settings silencer.

use crate::test_json::to_json;
use crate::{SettingsSilencer, SettingsSource};

#[test]
fn settings_silencer_serializes_in_field_order() {
    for (source, expected) in [
        (SettingsSource::Project, r#"{"source":"project","file":"pyproject.toml","setting":"lint.per-file-ignores","entry":"tests/**","rule":"S101","silenced":3}"#),
        (SettingsSource::Tao, r#"{"source":"tao","file":"pyproject.toml","setting":"lint.per-file-ignores","entry":"tests/**","rule":"S101","silenced":3}"#),
    ] {
        let entry = SettingsSilencer {
            source, file: "pyproject.toml".into(), setting: "lint.per-file-ignores".into(),
            entry: "tests/**".into(), rule: "S101".into(), silenced: 3,
        };
        assert_eq!(to_json(&entry), expected, "{source:?}");
    }
}
