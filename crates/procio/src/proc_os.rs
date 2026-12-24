#[cfg(windows)]
use crate::{os_job::OsJob, os_process::OsProcess};
#[cfg(unix)]
use ports::Clock;
#[cfg(windows)]
use std::io;
#[cfg(unix)]
use std::num::NonZeroU32;

pub(crate) trait ProcOs {
    #[cfg(unix)]
    fn kill_group(&self, pgid: NonZeroU32, clock: &dyn Clock);

    #[cfg(windows)]
    fn create_job(&self) -> io::Result<OsJob>;

    #[cfg(windows)]
    fn assign(&self, job: &OsJob, process: OsProcess) -> io::Result<()>;

    #[cfg(windows)]
    fn terminate(&self, job: &OsJob) -> io::Result<()>;

    #[cfg(windows)]
    fn resume_threads_of(&self, pid: u32) -> io::Result<()>;
}
