use std::io;

pub(crate) fn resumed(found: bool) -> io::Result<()> {
    if found {
        return Ok(());
    }
    Err(io::Error::other("no thread of the child process was found to resume"))
}
