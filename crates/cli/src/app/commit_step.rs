//! `CommitStep`: one commit of the change, with the rule file at it and at its only parent.
//!
//! No sibling unit test: it is plain data with no logic; `read_history` fills it and the zone integration test
//! `tests/world/approvals_real.rs` covers that.

use report::Oid;
use rules::RuleFile;

/// One commit between the base and the head, as the approval check and `cctao rules --loosened` read it.
pub(crate) struct CommitStep {
    /// The commit.
    pub id: Oid,
    /// Its author's email as stored (no `.mailmap`).
    pub email: String,
    /// Its author as stored, `Name <email>` (no `.mailmap`).
    pub author: String,
    /// Whether it has more than one parent.
    pub merge: bool,
    /// Its only parent; None for a merge or a root commit.
    pub parent: Option<Oid>,
    /// The rule file at this commit; None when it is missing, not UTF-8 or does not parse there.
    pub file: Option<RuleFile>,
    /// The rule file at its only parent; None for a merge, a root commit, or a file missing, not UTF-8 or not parsing
    /// there.
    pub parent_file: Option<RuleFile>,
}
