// codechi:test zit
use crate::proc_os::ProcOs;
use std::cell::RefCell;
#[cfg(unix)]
use std::num::NonZeroU32;
#[cfg(windows)]
use std::io;
#[cfg(unix)]
use ports::Clock;
#[cfg(windows)]
use crate::{os_job::OsJob, os_process::OsProcess};

#[derive(Default)]
pub(crate) struct StandInOs {
    pub(crate) calls: RefCell<Vec<String>>,
    #[cfg(windows)]
    pub(crate) fail: Option<&'static str>,
}

#[cfg(windows)]
impl StandInOs {
    fn step(&self, name: &'static str, code: i32) -> io::Result<()> {
        self.calls.borrow_mut().push(name.to_owned());
        if self.fail == Some(name) {
            return Err(io::Error::from_raw_os_error(code));
        }
        Ok(())
    }
}

impl ProcOs for StandInOs {
    #[cfg(unix)]
    fn kill_group(&self, pgid: NonZeroU32, clock: &dyn Clock) {
        self.calls.borrow_mut().push(format!("kill_group {pgid} {:?}", clock.now()));
    }

    #[cfg(windows)]
    fn create_job(&self) -> io::Result<OsJob> {
        self.step("create_job", 8)?;
        Ok(OsJob(Box::new(())))
    }

    #[cfg(windows)]
    fn assign(&self, _job: &OsJob, _process: OsProcess) -> io::Result<()> {
        self.step("assign", 5)
    }

    #[cfg(windows)]
    fn terminate(&self, _job: &OsJob) -> io::Result<()> {
        self.step("terminate", 6)
    }

    #[cfg(windows)]
    fn resume_threads_of(&self, _pid: u32) -> io::Result<()> {
        self.step("resume_threads_of", 87)?;
        crate::resumed::resumed(self.fail != Some("no_thread"))
    }
}
