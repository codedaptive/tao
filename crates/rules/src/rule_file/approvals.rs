//! `Approvals`: the rule file's `[approvals]` table.

use super::ApprovalsBy;

/// The rule file's top-level `[approvals]` table: with it, each exception's `approved` must name an email, and an
/// exception a change brings is checked against the commit that made it (SPEC-rules WO-rules-10). This crate reads
/// no git; the cli does the checking.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Approvals {
    /// How the approver is checked: as the commit's author, or as its signer.
    pub by: ApprovalsBy,
}
