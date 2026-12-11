//! `StatsArgs`: what `cctao stats` was asked for.
//! No sibling unit test: derives only; covered by args/parse_stats_args_tests.rs.

use super::Since;

/// The period to sum over (`--since`, `Since::Days(7)` when not given) and whether to print JSON (`--json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsArgs {
    pub since: Since,
    pub json: bool,
}
