// codechi:test zut
//! JSON names of settings sources.

use crate::test_json::to_json;
use crate::SettingsSource;

#[test]
fn settings_source_serializes_in_lowercase() {
    for (source, expected) in [(SettingsSource::Project, r#""project""#), (SettingsSource::Tao, r#""tao""#)] {
        assert_eq!(to_json(&source), expected, "{source:?}");
    }
}
