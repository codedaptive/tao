//! `StatsWorld`: what `cctao stats` reads from outside, as seams a test can replace.
//! No sibling unit test: a struct of seams with no behaviour; covered by app/run_stats_tests.rs.

use std::path::{Path, PathBuf};

pub struct StatsWorld<'a> {
    pub home: &'a dyn Fn() -> Option<PathBuf>,
    pub now: &'a dyn Fn() -> u64,
    pub read_log: &'a dyn Fn(Option<&Path>, &str) -> Option<String>,
}
