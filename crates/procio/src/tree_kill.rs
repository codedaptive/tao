#[cfg(unix)]
use crate::kill_group_cmd::kill_group_cmd;
#[cfg(unix)]
use crate::run_with::run_with;
use crate::tree::Tree;
#[cfg(windows)]
use crate::win32::terminate_job;
use ports::Clock;
#[cfg(unix)]
use ports::PathEnv;

impl Tree {
    #[cfg(unix)]
    pub(crate) fn kill(&self, clock: &impl Clock) {
        if let Some(pgid) = self.pgid {
            let _ = run_with(&kill_group_cmd(pgid), &PathEnv::default(), clock);
        }
    }

    #[cfg(windows)]
    pub(crate) fn kill(&self, _clock: &impl Clock) {
        let _ = terminate_job(&self.job);
    }
}
