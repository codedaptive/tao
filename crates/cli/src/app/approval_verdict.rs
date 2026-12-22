use ports::{CommitSignature, SignatureVerdict};
use rules::ApprovalsBy;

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
