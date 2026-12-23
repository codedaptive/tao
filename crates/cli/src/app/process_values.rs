use std::io;
use std::path::PathBuf;

pub struct ProcessValues<'a> {
    pub home: Option<PathBuf>,
    pub vars: engines::EnvVars,
    pub exe: io::Result<PathBuf>,
    pub interactive: bool,
    pub clock: &'a dyn ports::Clock,
}
