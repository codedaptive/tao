//! `unverified_of`: the report's `unverified` list from cli's approval check.

use crate::{ApprovalCheck, Unverified};
use rules::RuleFile;

/// One entry per exception of `rules`, in rule-file order, equal to the exception of some `check.unverified` entry,
/// with the first such entry's why. A `check.unverified` entry matching no exception of the file is ignored.
pub(crate) fn unverified_of(rules: &RuleFile, check: &ApprovalCheck) -> Vec<Unverified> {
    rules
        .exceptions
        .iter()
        .filter_map(|exception| {
            let (_, why) = check.unverified.iter().find(|(checked, _)| checked == exception)?;
            Some(Unverified {
                rule: exception.rule.clone(),
                path: exception.path.clone(),
                what: exception.what.clone(),
                expires: exception.expires.map(|date| date.to_string()).unwrap_or_default(),
                reason: exception.reason.clone(),
                approved: exception.approved.clone(),
                why: why.clone(),
            })
        })
        .collect()
}
