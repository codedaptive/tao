//! `Tree::kill`: end the processes still in a timed child's tree.
//!
//! No unit tests: a ZUT uses for real only pure code (rules/global.md rule 11), and this ends real processes. Proved
//! through `run` by the ZITs in `tests/run.rs` (`timeout_kills_a_grandchild_holding_stdout`,
//! `timeout_kills_and_reaps_the_child`) on unix and `tests/run_windows.rs` (`timeout_kills_cmd`,
//! `timeout_kills_a_grandchild_holding_stdout`) on Windows.

#[cfg(unix)]
use crate::kill_group_cmd::kill_group_cmd;
#[cfg(unix)]
use crate::run;
use crate::tree::Tree;
#[cfg(windows)]
use crate::win32::terminate_job;

impl Tree {
    /// Ends every process still in the tree: on unix SIGKILL to the child's process group, on Windows the job object
    /// terminated (each process exits with code 1). A process that left the group or job on its own is not ended.
    /// Every result is dropped: `run` calls this only on a path that is returning an error of its own, and the
    /// processes may have exited already.
    #[cfg(unix)]
    pub(crate) fn kill(&self) {
        if let Some(pgid) = self.pgid {
            let _ = run(&kill_group_cmd(pgid));
        }
    }

    /// See the unix form above.
    #[cfg(windows)]
    pub(crate) fn kill(&self) {
        let _ = terminate_job(&self.job);
    }
}
