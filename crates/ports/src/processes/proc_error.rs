
use std::ffi::OsString;
use std::time::Duration;

#[derive(Debug)]
pub enum ProcError {
    NotFound { program: OsString },
    Spawn { program: OsString, io: std::io::Error },
    TimedOut { program: OsString, after: Duration },
}
