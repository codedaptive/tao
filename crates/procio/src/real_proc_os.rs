use crate::proc_os::ProcOs;
use crate::real::Real;
#[cfg(unix)]
use crate::{kill_group_cmd::kill_group_cmd, run_with::run_with};
#[cfg(windows)]
use crate::{os_job::OsJob, os_process::OsProcess, win32};
#[cfg(unix)]
use ports::{Clock, PathEnv};
#[cfg(windows)]
use std::io;
#[cfg(unix)]
use std::num::NonZeroU32;
#[cfg(windows)]
use std::os::windows::io::{OwnedHandle, RawHandle};

impl ProcOs for Real {
    #[cfg(unix)]
    fn kill_group(&self, pgid: NonZeroU32, clock: &dyn Clock) {
        let _ = run_with(&kill_group_cmd(pgid), &PathEnv::default(), &clock, &Real, &Real);
    }

    #[cfg(windows)]
    fn create_job(&self) -> io::Result<OsJob> {
        Ok(OsJob(Box::new(win32::create_job()?)))
    }

    #[cfg(windows)]
    fn assign(&self, job: &OsJob, process: OsProcess) -> io::Result<()> {
        win32::assign_to_job(job_handle(job)?, process.0 as RawHandle)
    }

    #[cfg(windows)]
    fn terminate(&self, job: &OsJob) -> io::Result<()> {
        win32::terminate_job(job_handle(job)?)
    }

    #[cfg(windows)]
    fn resume_threads_of(&self, pid: u32) -> io::Result<()> {
        win32::resume_threads_of(pid)
    }
}

#[cfg(windows)]
fn job_handle(job: &OsJob) -> io::Result<&OwnedHandle> {
    job.0.downcast_ref::<OwnedHandle>().ok_or_else(|| io::ErrorKind::InvalidInput.into())
}
