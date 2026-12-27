// codechi:test zut
use crate::look_why::LookWhy;
use rules::HomeSetting;

#[test]
fn with_setting() {
    for (name, why, setting, expected) in [
        ("symlink", LookWhy::SymbolicLink, HomeSetting::RecordsThroughLinks, "is a symbolic link (override: records_through_links)"),
        ("reparse", LookWhy::ReparsePoint, HomeSetting::InstallRecordThroughLinks, "is a reparse point (override: install_record_through_links)"),
        ("folder", LookWhy::NotAFolder, HomeSetting::ConfigThroughLink, "is not a folder"),
        ("not a file", LookWhy::NotAFile, HomeSetting::ConfigThroughLink, "is not a file"),
        ("dangling", LookWhy::ReachesNothing, HomeSetting::RecordsThroughLinks, "is a link that reaches nothing"),
    ] {
        assert_eq!(why.with_setting(setting), expected, "{name}");
    }
}
