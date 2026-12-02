//! `governing_approvals`: whose `[approvals]` judges a change.

use crate::{Approvals, RuleFile};

/// The base's `[approvals]` when it has one, else now's (SPEC-rules WO-rules-10, whose `[approvals]` governs): a
/// change cannot switch off or soften the check that judges it. None when neither has one.
pub fn governing_approvals(base: &RuleFile, now: &RuleFile) -> Option<Approvals> {
    base.approvals.or(now.approvals)
}
