//! `today`: today's UTC day, read from the clock.

use crate::utc_date;
use rules::Date;
use std::time::{SystemTime, UNIX_EPOCH};

/// Today's UTC day, and its "YYYY-MM-DD" text. A clock set before the Unix epoch reads as its first second.
pub(crate) fn today() -> (Date, String) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let date = utc_date(secs);
    (date, date.to_string())
}
