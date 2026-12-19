// codechi:test zut

use super::ReportDay;
use rules::Date;

#[test]
fn report_day_at_utc_boundaries() {
    for (secs, date, year, month, day) in [
        (0, "1970-01-01", 1970, 1, 1),
        (951_782_400, "2000-02-29", 2000, 2, 29),
        (1_735_689_599, "2024-12-31", 2024, 12, 31),
        (1_735_689_600, "2025-01-01", 2025, 1, 1),
    ] {
        let report = ReportDay::at(secs);
        assert_eq!(report.date, date, "{secs}");
        assert_eq!(report.day, Date::new(year, month, day).unwrap(), "{secs}");
    }
}
