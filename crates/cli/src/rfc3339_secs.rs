//! `rfc3339_secs`: UTC RFC 3339 text, in the form `utc_rfc3339` writes, back to Unix seconds.

/// The Unix seconds of `text` when it is exactly `YYYY-MM-DDTHH:MM:SSZ`: year 1970 or later, month 1 to 12, a day
/// the month has (February 29 only in a leap year), hour below 24, minute and second below 60. Anything else is None.
pub(crate) fn rfc3339_secs(text: &str) -> Option<u64> {
    let bytes = text.as_bytes();
    if bytes.len() != 20 || [4, 7].iter().any(|&i| bytes[i] != b'-') {
        return None;
    }
    if (bytes[10], bytes[13], bytes[16], bytes[19]) != (b'T', b':', b':', b'Z') {
        return None;
    }
    let field = |from: usize, to: usize| {
        bytes[from..to].iter().try_fold(0u64, |n, &b| b.is_ascii_digit().then(|| n * 10 + u64::from(b - b'0')))
    };
    let (year, month, day) = (field(0, 4)?, field(5, 7)?, field(8, 10)?);
    let (hour, minute, second) = (field(11, 13)?, field(14, 16)?, field(17, 19)?);
    let valid = year >= 1970
        && (1..=12).contains(&month)
        && (1..=days_in_month(year, month)).contains(&day)
        && hour < 24
        && minute < 60
        && second < 60;
    valid.then(|| days_from_civil(year, month, day) * 86_400 + hour * 3600 + minute * 60 + second)
}

/// The days of `month` (1 to 12) in `year`, Gregorian: February has 29 in a year divisible by 4, except a century
/// year not divisible by 400.
fn days_in_month(year: u64, month: u64) -> u64 {
    match month {
        2 if year % 4 == 0 && (year % 100 != 0 || year % 400 == 0) => 29,
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}

/// The days from 1970-01-01 to the valid date `year-month-day` (year 1970 or later): Howard Hinnant's
/// `days_from_civil`, the inverse of the `civil_from_days` in `utc_rfc3339`, with the year shifted to start in March
/// so the leap day falls at its end.
fn days_from_civil(year: u64, month: u64, day: u64) -> u64 {
    let year = if month <= 2 { year - 1 } else { year };
    let era = year / 400;
    let year_of_era = year - era * 400;
    let month_from_march = if month > 2 { month - 3 } else { month + 9 };
    let day_of_year = (153 * month_from_march + 2) / 5 + day - 1;
    let day_of_era = year_of_era * 365 + year_of_era / 4 - year_of_era / 100 + day_of_year;
    era * 146_097 + day_of_era - 719_468
}
