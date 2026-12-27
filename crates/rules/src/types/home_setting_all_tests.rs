// codechi:test zut

use super::HomeSetting;

#[test]
fn home_setting_all_is_in_name_order() {
    let names = HomeSetting::ALL.map(HomeSetting::name);
    assert_eq!(
        names,
        ["config_through_link", "install_record_through_links", "records_through_links"],
        "ALL names"
    );
    assert!(names.windows(2).all(|pair| pair[0] < pair[1]), "ALL names are sorted");
    assert_eq!(
        HomeSetting::ALL,
        [
            HomeSetting::ConfigThroughLink,
            HomeSetting::InstallRecordThroughLinks,
            HomeSetting::RecordsThroughLinks,
        ],
        "ALL variants"
    );
}
