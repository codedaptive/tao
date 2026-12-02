//! `Tree`: what `run` holds to end a timed child and every process it started; a process that left the group or job
//! on its own is not ended.
//!
//! No unit tests: a ZUT uses for real only pure code (rules/global.md rule 11), and a `Tree` is made from a real
//! child (`tree_start.rs`). Proved through `run` by the ZITs in `tests/run.rs`
//! (`timeout_kills_a_grandchild_holding_stdout`, `timeout_kills_and_reaps_the_child`) on unix and
//! `tests/run_windows.rs` (`timeout_kills_cmd`, `timeout_kills_a_grandchild_holding_stdout`) on Windows.

#[cfg(unix)]
use std::num::NonZeroU32;

/// A timed child's process tree. On unix, its process group: `command_from` started the child in a group of its own,
/// so the group id is the child's pid (None only for a pid of 0, which names no group). The id stays reserved while
/// the child is unreaped, so `run` ends the tree before it reaps the child.
#[cfg(unix)]
pub(crate) struct Tree {
    pub(crate) pgid: Option<NonZeroU32>,
}

/// A timed child's process tree. On Windows, the job object the child was put in before it started, so every
/// process it starts is in the job too. Dropping the tree closes the handle and leaves the processes running.
#[cfg(windows)]
pub(crate) struct Tree {
    pub(crate) job: std::os::windows::io::OwnedHandle,
}
