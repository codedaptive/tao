//! `Tree::start`: the tree of a child just spawned with a timeout.
//!
//! No unit tests: a ZUT uses for real only pure code (rules/global.md rule 11), and this drives a real child. Proved
//! through `run` by the ZITs in `tests/run.rs` (`timeout_kills_a_grandchild_holding_stdout`,
//! `timeout_kills_and_reaps_the_child`) on unix and `tests/run_windows.rs` (`timeout_kills_cmd`,
//! `timeout_kills_a_grandchild_holding_stdout`) on Windows.

use std::io;
use std::process::Child;

#[cfg(unix)]
use std::num::NonZeroU32;
#[cfg(windows)]
use std::os::windows::io::AsRawHandle;

use crate::tree::Tree;
#[cfg(windows)]
use crate::win32::{assign_to_job, create_job, resume_threads_of};

impl Tree {
    /// The tree of `child`, which `command_from` spawned for a `Cmd` with a timeout. On unix the child is already
    /// the leader of its own group, so this only names it and never fails. On Windows the child was spawned
    /// suspended: it is put in a new job object, then its main thread is resumed, so nothing it starts escapes the
    /// job. Any failure there is the error, the child still suspended; the job's handle closes as it drops.
    #[cfg(unix)]
    pub(crate) fn start(child: &Child) -> io::Result<Tree> {
        Ok(Tree { pgid: NonZeroU32::new(child.id()) })
    }

    /// See the unix form above.
    #[cfg(windows)]
    pub(crate) fn start(child: &Child) -> io::Result<Tree> {
        let job = create_job()?;
        assign_to_job(&job, child.as_raw_handle())?;
        resume_threads_of(child.id())?;
        Ok(Tree { job })
    }
}
