// codechi:test zut
use super::Date;

#[test]
fn unix_secs() {
    for (label, year, month, day, expected) in [
        ("epoch", 1970, 1, 1, Some(0)),
        ("before epoch", 1969, 12, 31, None),
        ("first date", 1, 1, 1, None),
        ("leap century", 2000, 2, 29, Some(951_782_400)),
        ("common century", 2100, 3, 1, Some(4_107_542_400)),
        ("last date", 9999, 12, 31, Some(253_402_214_400)),
    ] {
        assert_eq!(Date::new(year, month, day).unwrap().unix_secs(), expected, "{label}");
    }
    for year in (1970..=9999).step_by(17) {
        for month in 1..=12 {
            for date in (1..=31).filter_map(|day| Date::new(year, month, day)) {
                assert_eq!(Date::from_unix_secs(date.unix_secs().unwrap()), date, "round trip {date}");
            }
        }
    }
}
