//! `ApprovalCheck`: what cli checked of the exceptions' approvals on this run.

use rules::{ApprovalsBy, Exception};

/// cli's input: what it checked under `--base` with `[approvals]` governing. `by` is the governing table's `by`
/// (`rules::governing_approvals`), None without one; `checked` is true when cli checked approvals on this run;
/// `unverified` holds each exception cli checked and did not verify, with the verdict's why. A verified exception
/// gets no entry. An entry is matched by equality against the rule file's exceptions.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ApprovalCheck {
    pub by: Option<ApprovalsBy>,
    pub checked: bool,
    pub unverified: Vec<(Exception, String)>,
}
