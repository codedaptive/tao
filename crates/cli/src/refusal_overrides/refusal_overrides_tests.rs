// codechi:test zut
use crate::refusal_overrides::RefusalOverrides;
use rules::HomeSetting;

#[test]
fn in_force() {
    use HomeSetting::*;
    for (name, settings, expected) in [
        ("none", vec![], vec![]),
        ("records", vec![RecordsThroughLinks], vec!["records_through_links"]),
        ("reverse", vec![RecordsThroughLinks, InstallRecordThroughLinks, ConfigThroughLink], vec!["config_through_link", "install_record_through_links", "records_through_links"]),
    ] {
        let mut overrides = RefusalOverrides::default();
        for setting in settings { overrides.set(setting); }
        assert_eq!(overrides.in_force(), expected, "{name}");
    }
}

#[test]
fn has() {
    use HomeSetting::*;
    for (name, set, queried, expected) in [
        ("unset", None, RecordsThroughLinks, false),
        ("set", Some(RecordsThroughLinks), RecordsThroughLinks, true),
        ("other", Some(RecordsThroughLinks), ConfigThroughLink, false),
    ] {
        let mut overrides = RefusalOverrides::default();
        if let Some(setting) = set { overrides.set(setting); }
        assert_eq!(overrides.has(queried), expected, "{name}");
    }
}
