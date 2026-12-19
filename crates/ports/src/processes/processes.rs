use super::{Cmd, Output, PathEnv, ProcError};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

pub trait Processes {
    fn run(&self, cmd: &Cmd, env: &PathEnv) -> Result<Output, ProcError>;
    fn which(&self, program: &OsStr, env: &PathEnv) -> Option<PathBuf>;
    fn which_in_dir(&self, dir: &Path, name: &OsStr, env: &PathEnv) -> Option<PathBuf>;
}
