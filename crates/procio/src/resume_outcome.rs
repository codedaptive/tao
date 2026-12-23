use std::io;

pub(crate) fn resume_outcome(previous: u32) -> io::Result<()> {
    match previous {
        u32::MAX => Err(io::Error::last_os_error()),
        _ => Ok(()),
    }
}
