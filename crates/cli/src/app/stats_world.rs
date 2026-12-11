//! `StatsWorld`: what `cctao stats` reads from outside, as seams a test can replace.
//! No sibling unit test: a struct of seams with no behaviour; covered by app/run_stats_tests.rs.

use std::path::{Path, PathBuf};

/// The home folder (None when its variable is unset or empty), the clock in Unix seconds, and `read_log(home, name)`:
/// the text of `<home>/.local/state/cctao/<name>`, None when it is absent or cannot be read, or there is no home
/// folder. `StatsWorld::real` wires them to the process; tests pass closures.
pub struct StatsWorld<'a> {
    pub home: &'a dyn Fn() -> Option<PathBuf>,
    pub now: &'a dyn Fn() -> u64,
    pub read_log: &'a dyn Fn(Option<&Path>, &str) -> Option<String>,
}
