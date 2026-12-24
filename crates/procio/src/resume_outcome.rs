use std::io;

pub(crate) fn resume_outcome(previous: u32, last_error: impl FnOnce() -> io::Error) -> io::Result<()> {
    match previous {
        u32::MAX => Err(last_error()),
        _ => Ok(()),
    }
}
