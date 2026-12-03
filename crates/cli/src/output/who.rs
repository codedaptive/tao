//! `Who`: the commit that made a loosening, and its author.
//!
//! No sibling unit test: it is plain data with no logic; the ZIT `tests/world/approvals_real.rs` covers it.

/// The last commit, not a merge, that made a loosening (SPEC-baseline, "Who made it").
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Who {
    /// The commit's full id.
    pub commit: String,
    /// Its author as stored, `Name <email>` (no `.mailmap`).
    pub author: String,
}
