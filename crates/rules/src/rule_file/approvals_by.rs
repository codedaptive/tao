//! `ApprovalsBy`: how the `[approvals]` table checks an exception's approver against git.

/// The `by` of `[approvals]` (SPEC-rules WO-rules-10, the switch).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ApprovalsBy {
    /// `by = "author"`: the commit that made the exception has the approver's email as its author's email.
    Author,
    /// `by = "signature"`: git judges that commit's signature good, and its signer names the approver's email.
    Signature,
}
