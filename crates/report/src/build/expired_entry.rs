//! `expired_entry`: the report's entry for an expired exception.

use crate::Expired;
use rules::Exception;

/// The report's entry for an expired exception; None only without `expires`, which `exceptions_expired` never lists,
/// so nothing is dropped.
pub(crate) fn expired_entry(exception: &Exception) -> Option<Expired> {
    let date = exception.expires?;
    Some(Expired {
        rule: exception.rule.clone(),
        path: exception.path.clone(),
        what: exception.what.clone(),
        expires: date.to_string(),
        reason: exception.reason.clone(),
        approved: exception.approved.clone(),
    })
}
