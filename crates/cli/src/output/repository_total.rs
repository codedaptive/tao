//! `RepositoryTotal`: one repository's line of `cctao stats`.
//! No sibling unit test: derives only; covered by output/stats_text_tests.rs.

/// The checks the savings log counted for one rule file's folder in the period, and the tokens they saved.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RepositoryTotal {
    pub folder: String,
    pub checks: u64,
    pub tokens_saved: u64,
}
