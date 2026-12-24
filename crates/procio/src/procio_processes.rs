use crate::real::Real;
use crate::run_with::run_with;
use crate::which_with::which_with;
use crate::which_in_dir_with::which_in_dir_with;
use crate::Procio;
use ports::{Clock, Cmd, Output, PathEnv, ProcError, Processes};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

impl<C: Clock> Processes for Procio<C> {
    fn run(&self, cmd: &Cmd, env: &PathEnv) -> Result<Output, ProcError> {
        run_with(cmd, env, &self.0, &Real, &Real)
    }

    fn which(&self, program: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        which_with(program, env)
    }

    fn which_in_dir(&self, dir: &Path, name: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        which_in_dir_with(dir, name, env)
    }
}
