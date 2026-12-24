#[cfg(windows)]
use crate::os_process::OsProcess;
use crate::proc_os::ProcOs;
use crate::tree::Tree;
use std::io;
#[cfg(unix)]
use std::num::NonZeroU32;

impl<'os> Tree<'os> {
    #[cfg(unix)]
    pub(crate) fn start(os: &'os dyn ProcOs, pid: u32) -> io::Result<Tree<'os>> {
        Ok(Tree { os, pgid: NonZeroU32::new(pid) })
    }

    #[cfg(windows)]
    pub(crate) fn start(os: &'os dyn ProcOs, pid: u32, process: OsProcess) -> io::Result<Tree<'os>> {
        let job = os.create_job()?;
        os.assign(&job, process)?;
        os.resume_threads_of(pid)?;
        Ok(Tree { os, job })
    }
}
