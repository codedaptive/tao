#[cfg(windows)]
use crate::os_job::OsJob;
use crate::proc_os::ProcOs;
#[cfg(unix)]
use std::num::NonZeroU32;

pub(crate) struct Tree<'os> {
    pub(crate) os: &'os dyn ProcOs,
    #[cfg(unix)]
    pub(crate) pgid: Option<NonZeroU32>,
    #[cfg(windows)]
    pub(crate) job: OsJob,
}
