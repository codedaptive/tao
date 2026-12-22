use std::ffi::OsString;
use std::io;
use std::path::PathBuf;

pub struct ProcessValues<'a> {
    pub home: Option<PathBuf>,
    pub path_var: Option<OsString>,
    pub exe: io::Result<PathBuf>,
    pub interactive: bool,
    pub clock: &'a dyn ports::Clock,
}
