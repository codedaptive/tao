// codechi:test zut
use super::Date;

#[test]
fn from_unix_secs() {
    for (label, secs, year, month, day) in [
        ("epoch", 0, 1970, 1, 1),
        ("last second of day", 86_399, 1970, 1, 1),
        ("next midnight", 86_400, 1970, 1, 2),
        ("leap century", 951_782_400, 2000, 2, 29),
        ("within day", 1_700_000_000, 2023, 11, 14),
        ("last second held", 253_402_300_799, 9999, 12, 31),
        ("first clamped second", 253_402_300_800, 9999, 12, 31),
        ("maximum input", u64::MAX, 9999, 12, 31),
    ] {
        assert_eq!(Date::from_unix_secs(secs), Date::new(year, month, day).unwrap(), "{label}");
    }
    for s in (0..253_402_300_799).step_by(10_000_019) {
        assert_eq!(Date::from_unix_secs(s).unix_secs(), Some(s - s % 86_400), "midnight for {s}");
    }
}
