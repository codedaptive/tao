//! `Since`: the period `cctao stats --since` sums over.
//! No sibling unit test: derives only; covered by args/parse_stats_args_tests.rs.

/// Where the period starts: `Days(n)` and `Hours(n)` count back from now, `From(secs)` is the Unix seconds of 00:00 UTC
/// on the date given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Since {
    Days(u64),
    Hours(u64),
    From(u64),
}
