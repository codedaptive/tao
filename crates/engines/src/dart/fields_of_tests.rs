// codechi:test zut
use super::fields_of;

#[test]
fn fields_of_matches_records() {
    let rows: &[(&str, &[&str])] = &[
        ("a|b\\", &["a", "b\\"]),
        (r"a\|b|c\\d|", &["a|b", r"c\d", ""]),
        (r"a\cd", &["acd"]),
        ("", &[""]),
        ("|a||", &["", "a", "", ""]),
    ];
    for &(line, expected) in rows {
        assert_eq!(fields_of(line), expected, "{line:?}");
    }
}
