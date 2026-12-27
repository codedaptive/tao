// codechi:test zut

use super::HomeSetting;

#[test]
fn home_setting_from_name_reads_only_listed_names() {
    for (name, setting) in [
        ("config_through_link", Some(HomeSetting::ConfigThroughLink)),
        ("install_record_through_links", Some(HomeSetting::InstallRecordThroughLinks)),
        ("records_through_links", Some(HomeSetting::RecordsThroughLinks)),
        ("nope", None),
        ("Config_Through_Link", None),
    ] {
        assert_eq!(HomeSetting::from_name(name), setting, "{name:?}");
    }
}
