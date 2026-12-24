// codechi:test zut

use super::ReportDay;
use rules::Date;

#[test]
fn report_day_at_epoch() {
    let epoch = ReportDay::at(0);
    assert_eq!(epoch.date, "1970-01-01");
    assert_eq!(epoch.day, Date::new(1970, 1, 1).unwrap());
}
