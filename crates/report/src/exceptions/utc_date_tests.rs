// codechi:test zut
use crate::utc_date;
use rules::Date;

#[test]
fn utc_date_gives_the_utc_day_holding_the_second() {
    assert_eq!(utc_date(86_400), Date::new(1970, 1, 2).unwrap());
}
