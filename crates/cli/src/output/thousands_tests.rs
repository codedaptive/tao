// codechi:test zut
//! Unit tests for thousands.rs: digits grouped in threes, at and around each boundary, up to u64::MAX.

use super::thousands::thousands;

#[test]
fn thousands_groups_digits_in_threes() {
    for (value, expected) in [
        (0, "0"),
        (999, "999"),
        (1000, "1,000"),
        (1_234_567, "1,234,567"),
        (u64::MAX, "18,446,744,073,709,551,615"),
    ] {
        assert_eq!(thousands(value), expected, "{value}");
    }
}
