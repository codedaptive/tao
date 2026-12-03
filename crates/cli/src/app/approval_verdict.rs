//! `approval_verdict`: whether one commit is the approver's, under `[approvals]`'s `by`.

use ccvcslib::{CommitSignature, SignatureVerdict};
use rules::ApprovalsBy;

/// None when the commit is the approver's; else why not (SPEC-rules WO-rules-10, the commit that made an exception).
/// Emails are compared with ASCII case ignored. Under `Author`, `author_email` must be `approver`. Under `Signature`,
/// only a `Good` verdict counts (a good signature by a key of unknown validity, expired or revoked does not), and its
/// signer, taken as the email in `Name <email>` or else as written, must be `approver`; any other verdict, no
/// signature at all, or a good one with no signer is `no good signature`.
pub(crate) fn approval_verdict(
    by: ApprovalsBy,
    approver: &str,
    author_email: &str,
    signature: Option<&CommitSignature>,
) -> Option<String> {
    match by {
        ApprovalsBy::Author if author_email.eq_ignore_ascii_case(approver) => None,
        ApprovalsBy::Author => Some(format!("author {author_email} is not the approver {approver}")),
        ApprovalsBy::Signature => {
            let Some(CommitSignature { verdict: SignatureVerdict::Good, signer: Some(signer), .. }) = signature else {
                return Some("no good signature".to_string());
            };
            let email = rules::approver_email(signer).unwrap_or(signer);
            (!email.eq_ignore_ascii_case(approver))
                .then(|| format!("signed by {signer}, not the approver {approver}"))
        }
    }
}
