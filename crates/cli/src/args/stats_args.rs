//! `StatsArgs`: what `cctao stats` was asked for.

use super::Since;

/// The period to sum over (`--since`, `Since::Days(7)` when not given) and whether to print JSON (`--json`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct StatsArgs {
    pub since: Since,
    pub json: bool,
}
