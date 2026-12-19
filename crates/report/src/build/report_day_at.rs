use super::ReportDay;

impl ReportDay {
    pub(crate) fn at(wall_secs: u64) -> ReportDay {
        let day = crate::utc_date(wall_secs);
        ReportDay { day, date: day.to_string() }
    }
}
