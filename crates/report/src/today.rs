//! `today`: today's UTC day, read from the clock.
//! No sibling unit test: it is clock wiring, covered by the ZITs `tests/compare.rs`, `tests/new_only.rs` and
//! `tests/no_base.rs`.

use crate::utc_date;
use rules::Date;
use std::time::{SystemTime, UNIX_EPOCH};

/// Today's UTC day, and its "YYYY-MM-DD" text. A clock set before the Unix epoch reads as its first second.
pub(crate) fn today() -> (Date, String) {
    let secs = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |since| since.as_secs());
    let date = utc_date(secs);
    (date, date.to_string())
}
