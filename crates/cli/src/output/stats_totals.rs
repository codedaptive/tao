//! `StatsTotals`: what `cctao stats` found in the savings log over its period.
//! No sibling unit test: derives only; covered by output/stats_text_tests.rs.

use super::RepositoryTotal;

/// The period's start (Unix seconds), each repository's totals (most saved first, ties by folder ascending), and
/// the checks and tokens saved over all of them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StatsTotals {
    pub since: u64,
    pub repositories: Vec<RepositoryTotal>,
    pub checks: u64,
    pub tokens_saved: u64,
}
