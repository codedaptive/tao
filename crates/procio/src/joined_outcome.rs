use std::io;

pub(crate) fn joined_outcome<T>(joined: std::thread::Result<io::Result<T>>) -> io::Result<T> {
    joined.unwrap_or_else(|_| Err(io::Error::other("a pipe thread panicked")))
}
