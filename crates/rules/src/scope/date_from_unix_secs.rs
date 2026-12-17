use super::Date;

const LAST_SECOND: u64 = 253_402_300_799;

impl Date {
    pub fn from_unix_secs(secs: u64) -> Date {
        let from_march_0 = secs.min(LAST_SECOND) / 86_400 + 719_468;
        let day_of_era = from_march_0 % 146_097;
        let year_of_era =
            (day_of_era - day_of_era / 1_460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
        let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
        let month_from_march = (5 * day_of_year + 2) / 153;
        let (month, next_year) = if month_from_march < 10 {
            (month_from_march + 3, 0)
        } else {
            (month_from_march - 9, 1)
        };
        Date {
            year: (from_march_0 / 146_097 * 400 + year_of_era + next_year) as u16,
            month: month as u8,
            day: (day_of_year - (153 * month_from_march + 2) / 5 + 1) as u8,
        }
    }
}
