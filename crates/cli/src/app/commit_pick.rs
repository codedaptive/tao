//! `CommitPick`: which commit made an exception or a loosening, as `pick_commit` finds it.
//!
//! No sibling unit test: it is plain data with no logic; `pick_commit_tests.rs` covers what it carries.

/// The commit that made an exception or a loosening among a change's steps.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CommitPick {
    /// The step (an index into the steps) that made it: the newest one that is not a merge.
    Made(usize),
    /// Some step holds it, but only a merge made it.
    InMerge,
    /// No step holds it.
    NotCommitted,
}
