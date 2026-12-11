//! `approval_check_of`: `cctao check`'s approval check, asked of the base when there is one.

use super::{BaseError, CheckWorld};
use report::{ApprovalCheck, Oid};
use rules::RuleFile;
use std::path::Path;

/// The approval check: without a base nothing is checked and `by` is now's table's; with one, `approvals` asked of
/// the base commit and `rev` as given, its error as it gives it.
pub(crate) fn approval_check_of(
    rev: Option<&str>,
    path: &Path,
    rf: &RuleFile,
    base: Option<&Oid>,
    world: &CheckWorld,
) -> Result<ApprovalCheck, BaseError> {
    let Some(oid) = base else {
        return Ok(ApprovalCheck { by: rf.approvals.map(|a| a.by), checked: false, unverified: vec![] });
    };
    (world.approvals)(path, rf, oid, rev.unwrap_or_default())
}
