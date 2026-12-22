// codechi:test zut

use super::ReportDay;

#[test]
fn report_day_at_epoch() {
    assert_eq!(ReportDay::at(0).date, "1970-01-01");
}
