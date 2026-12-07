//! `brought_with_approvers`: the exceptions a change brings, new approvers included: the ones `[approvals]` checks.

use super::covers_exception::covers_exception;
use super::exception_loosenings::exception_loosenings;
use super::new_approver::new_approver;
use super::Loosening;
use crate::{Exception, RuleFile};

/// The exceptions of `now` that a change from `base` brings, the set `[approvals]` checks (SPEC-rules WO-rules-10,
/// which exceptions are checked), in now's file order, each once: those `loosened` lists as ExceptionAdded or
/// ExpiryLater with that loosening, and those whose approver is new against the base exceptions covering them
/// (`new_approver`) with None, since `loosened` does not list a new approver: it loosens nothing. One both later and
/// newly approved carries its ExpiryLater. This crate reads no git; cli checks each one's commit.
pub fn brought_with_approvers<'a>(base: &RuleFile, now: &'a RuleFile) -> Vec<(&'a Exception, Option<Loosening>)> {
    let loosenings = exception_loosenings(base, now);
    now.exceptions
        .iter()
        .filter_map(|later| {
            if let Some((_, loosening)) = loosenings.iter().find(|(brought, _)| std::ptr::eq(*brought, later)) {
                return Some((later, Some(loosening.clone())));
            }
            let coverers: Vec<&Exception> =
                base.exceptions.iter().filter(|earlier| covers_exception(earlier, later)).collect();
            new_approver(&coverers, later).then_some((later, None))
        })
        .collect()
}
