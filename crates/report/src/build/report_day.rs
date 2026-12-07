//! `ReportDay`: the day a report judges its exceptions on, with that day's text as the report's date.

use rules::Date;

/// The day the exceptions are judged on, and its "YYYY-MM-DD" text, carried as the report's `date`.
pub(crate) struct ReportDay {
    pub(crate) day: Date,
    pub(crate) date: String,
}
