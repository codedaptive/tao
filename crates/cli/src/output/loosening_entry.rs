//! `LooseningEntry`: one loosening `cctao rules --loosened` lists, with who made it and its approval.
//!
//! No sibling unit test: it is plain data with no logic; the ZIT `tests/world/approvals_real.rs` covers it.

use super::who::Who;

/// One loosening since the base (SPEC-baseline, "What a change loosened"): the commit that made it, or why there is
/// none, and, for an exception `[approvals]` checks, whether it is the approver's.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LooseningEntry {
    pub loosening: rules::Loosening,
    /// The commit that made it; None when no single plain commit did.
    pub who: Option<Who>,
    /// Why `who` is None (`not committed`, or `made across several commits or in a merge`); Some exactly then.
    pub why: Option<String>,
    /// `verified` or `not verified: <why>` for an exception `[approvals]` checks; None where nothing is checked.
    pub approval: Option<String>,
}
