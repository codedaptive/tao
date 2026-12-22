// codechi:test zut
use super::fields_of;

#[test]
fn fields_of_matches_records() {
    assert_eq!(fields_of(r"a\|b|c\\d|"), ["a|b", r"c\d", ""]);
}
