//! `brought_exceptions`: the exceptions a change brings, the ones `[approvals]` checks.

use super::exception_loosenings::exception_loosenings;
use super::Loosening;
use crate::{Exception, RuleFile};

/// The exceptions of `now` that a change from `base` brings, each with its loosening, in now's file order: those
/// `loosened` lists as ExceptionAdded or ExpiryLater (SPEC-rules WO-rules-10, which exceptions are checked). An
/// exception whose `reason` or `approved` alone changed, or that the base already holds, is not brought. cli finds
/// each one's commit and checks its approver; this crate reads no git.
pub fn brought_exceptions<'a>(base: &RuleFile, now: &'a RuleFile) -> Vec<(&'a Exception, Loosening)> {
    exception_loosenings(base, now)
}
