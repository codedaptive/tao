//! `exception_verdict`: the commit that made one exception, and whether it is the approver's.

use super::approval_verdict::approval_verdict;
use super::commit_pick::CommitPick;
use super::commit_step::CommitStep;
use super::exception_pick::exception_pick;
use ccvcslib::{CommitSignature, VcsError};
use report::Oid;
use rules::{ApprovalsBy, Exception};

/// The step that made `exception` (`exception_pick`) and None when that commit is the approver's, else why not:
/// `not committed`, `made in a merge`, `approved names no email`, or `approval_verdict`'s why. `signature` is asked
/// only under `Signature`, only of the commit picked; its error is returned.
pub(crate) fn exception_verdict(
    by: ApprovalsBy,
    exception: &Exception,
    steps: &[CommitStep],
    signature: &dyn Fn(&Oid) -> Result<CommitSignature, VcsError>,
) -> Result<(CommitPick, Option<String>), VcsError> {
    let pick = exception_pick(exception, steps);
    let why = match pick {
        CommitPick::NotCommitted => Some("not committed".to_string()),
        CommitPick::InMerge => Some("made in a merge".to_string()),
        CommitPick::Made(i) => match rules::approver_email(&exception.approved) {
            None => Some("approved names no email".to_string()),
            Some(approver) => match by {
                ApprovalsBy::Author => approval_verdict(by, approver, &steps[i].email, None),
                ApprovalsBy::Signature => {
                    approval_verdict(by, approver, &steps[i].email, Some(&signature(&steps[i].id)?))
                }
            },
        },
    };
    Ok((pick, why))
}
