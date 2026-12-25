// codechi:test zut
use super::env_name_starts_with;
use std::ffi::OsStr;

#[test]
fn env_name_starts_with_matches_the_head_by_the_platform_case_rule() {
    let rows: [(&str, bool, bool); 14] = [
        ("HADOLINT_IGNORE", false, true),
        ("HADOLINT_IGNORE", true, true),
        ("HADOLINT_", false, true),
        ("HADOLINT_", true, true),
        ("hadolint_ignore", false, false),
        ("hadolint_ignore", true, true),
        ("Hadolint_Foo", false, false),
        ("Hadolint_Foo", true, true),
        ("HADOLINT", false, false),
        ("hadolint", true, false),
        ("XHADOLINT_IGNORE", true, false),
        ("xhadolint_ignore", true, false),
        ("PATH", true, false),
        ("", true, false),
    ];
    for (key, windows, want) in rows {
        assert_eq!(env_name_starts_with(OsStr::new(key), "HADOLINT_", windows), want, "{key}, windows {windows}");
    }
}
