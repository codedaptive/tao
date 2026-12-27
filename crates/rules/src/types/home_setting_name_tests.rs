// codechi:test zut

use super::HomeSetting;

#[test]
fn home_setting_name_gives_each_spelling() {
    const ROWS: [(HomeSetting, &str, &str); 3] = [
        (HomeSetting::ConfigThroughLink, HomeSetting::ConfigThroughLink.name(), "config_through_link"),
        (
            HomeSetting::InstallRecordThroughLinks,
            HomeSetting::InstallRecordThroughLinks.name(),
            "install_record_through_links",
        ),
        (HomeSetting::RecordsThroughLinks, HomeSetting::RecordsThroughLinks.name(), "records_through_links"),
    ];
    for (setting, const_name, name) in ROWS {
        assert_eq!(const_name, name, "{setting:?}");
    }
}
