use std::io;

pub(crate) fn checked(result: i32, last_error: impl FnOnce() -> io::Error) -> io::Result<()> {
    match result {
        0 => Err(last_error()),
        _ => Ok(()),
    }
}
