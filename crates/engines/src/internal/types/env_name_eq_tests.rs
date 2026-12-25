// codechi:test zut
use super::env_name_eq;
use std::ffi::OsStr;

#[test]
fn env_name_eq_matches_by_the_platform_case_rule() {
    let rows: [(&str, &str, bool, bool); 10] = [
        ("HOME", "HOME", false, true),
        ("HOME", "HOME", true, true),
        ("home", "HOME", false, false),
        ("home", "HOME", true, true),
        ("HoMe", "HOME", true, true),
        ("HOME", "home", true, true),
        ("HOMEX", "HOME", true, false),
        ("HOM", "HOME", true, false),
        ("", "", false, true),
        ("PATH", "HOME", true, false),
    ];
    for (key, name, windows, want) in rows {
        assert_eq!(env_name_eq(OsStr::new(key), name, windows), want, "{key} vs {name}, windows {windows}");
    }
}
