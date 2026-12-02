//! `approvals_loosenings`: whether a change softened or removed the rule file's `[approvals]`.

use super::{Loosening, LooseningKind};
use crate::{ApprovalsBy, RuleFile};

/// ApprovalsWeakened, `about` "approvals", when the base has `[approvals]` and now has none (`before` the base's
/// `by`, `after` None), or when the base's `by` is signature and now's is author (`before` "signature", `after`
/// "author"). Nothing otherwise: author to signature, a table added, none on either side, or unchanged.
pub(super) fn approvals_loosenings(base: &RuleFile, now: &RuleFile) -> Vec<Loosening> {
    let earlier = match base.approvals {
        Some(approvals) => approvals.by,
        None => return Vec::new(),
    };
    let later = now.approvals.map(|approvals| approvals.by);
    match (earlier, later) {
        (_, None) | (ApprovalsBy::Signature, Some(ApprovalsBy::Author)) => vec![Loosening {
            kind: LooseningKind::ApprovalsWeakened,
            about: "approvals".to_string(),
            before: Some(earlier.name().to_string()),
            after: later.map(|by| by.name().to_string()),
        }],
        _ => Vec::new(),
    }
}
