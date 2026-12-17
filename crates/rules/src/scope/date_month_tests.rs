// codechi:test zut
use super::Date;

#[test]
fn month() {
    for (label, date, expected) in [
        ("leap day", Date::new(2024, 2, 29), 2),
        ("first date", Date::new(1, 1, 1), 1),
    ] {
        assert_eq!(date.unwrap().month(), expected, "{label}");
    }
}
