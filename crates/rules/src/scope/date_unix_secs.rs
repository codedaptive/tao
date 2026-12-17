use super::Date;

impl Date {
    pub fn unix_secs(self) -> Option<u64> {
        if self.year < 1970 {
            return None;
        }
        let month = u64::from(self.month);
        let year = u64::from(self.year) - u64::from(month <= 2);
        let year_of_era = year % 400;
        let month_from_march = if month > 2 { month - 3 } else { month + 9 };
        let day_of_year = (153 * month_from_march + 2) / 5 + u64::from(self.day) - 1;
        let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
        Some((year / 400 * 146_097 + day_of_era - 719_468) * 86_400)
    }
}
