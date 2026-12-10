//! `Since`: the period `cctao stats --since` sums over.

/// Where the period starts: `Days(n)` and `Hours(n)` count back from now, `From(secs)` is the Unix seconds of 00:00 UTC
/// on the date given.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Since {
    Days(u64),
    Hours(u64),
    From(u64),
}
