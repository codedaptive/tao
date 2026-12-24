use std::io;
use std::os::windows::io::{HandleOrNull, OwnedHandle};

pub(crate) fn job_from(job: HandleOrNull, last_error: impl FnOnce() -> io::Error) -> io::Result<OwnedHandle> {
    OwnedHandle::try_from(job).map_err(|_| last_error())
}
