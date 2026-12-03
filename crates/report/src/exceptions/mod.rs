//! The rule file's exceptions: splitting findings by them, counting the silenced by rule, the unverified ones, and
//! the UTC day they are judged on.

mod silenced_by_rule;
mod split_by_exceptions;
mod today;
mod unverified_of;
mod utc_date;
mod utc_day;

#[cfg(test)]
mod silenced_by_rule_tests;
#[cfg(test)]
mod split_by_exceptions_tests;
#[cfg(test)]
mod unverified_of_tests;
#[cfg(test)]
mod utc_date_tests;
#[cfg(test)]
mod utc_day_tests;

pub use split_by_exceptions::split_by_exceptions;
pub use utc_date::utc_date;

pub(crate) use silenced_by_rule::silenced_by_rule;
pub(crate) use today::today;
pub(crate) use unverified_of::unverified_of;

use utc_day::utc_day;
