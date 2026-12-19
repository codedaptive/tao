#[cfg(unix)]
use crate::kill_group_cmd::kill_group_cmd;
#[cfg(unix)]
use crate::Procio;
#[cfg(unix)]
use ports::{PathEnv, Processes};
use crate::tree::Tree;
#[cfg(windows)]
use crate::win32::terminate_job;

impl Tree {
    #[cfg(unix)]
    pub(crate) fn kill(&self) {
        if let Some(pgid) = self.pgid {
            let _ = Procio.run(&kill_group_cmd(pgid), &PathEnv::default());
        }
    }

    #[cfg(windows)]
    pub(crate) fn kill(&self) {
        let _ = terminate_job(&self.job);
    }
}
