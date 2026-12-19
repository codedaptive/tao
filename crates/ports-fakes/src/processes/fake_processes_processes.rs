use super::FakeProcesses;
use ports::{Cmd, Output, PathEnv, ProcError, Processes};
use std::ffi::OsStr;
use std::path::{Path, PathBuf};

fn has_separator(name: &OsStr) -> bool {
    name.as_encoded_bytes().iter().any(|&byte| std::path::is_separator(char::from(byte)))
}

impl Processes for FakeProcesses {
    fn run(&self, cmd: &Cmd, env: &PathEnv) -> Result<Output, ProcError> {
        let answer = self.which(&cmd.program, env)
            .and_then(|path| self.files.get(&path))
            .and_then(Option::as_ref)
            .ok_or_else(|| ProcError::NotFound { program: cmd.program.clone() })?;
        answer(cmd)
    }

    fn which(&self, program: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        if program.is_empty() {
            return None;
        }
        let executable = |path: &PathBuf| self.files.get(path).is_some_and(Option::is_some);
        if has_separator(program) {
            return Some(PathBuf::from(program)).filter(executable);
        }
        std::env::split_paths(env.path.as_ref()?)
            .filter(|dir| dir.is_absolute())
            .map(|dir| dir.join(program))
            .find(executable)
    }

    fn which_in_dir(&self, dir: &Path, name: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        if !dir.is_absolute() || name.is_empty() || has_separator(name) {
            return None;
        }
        self.which(dir.join(name).as_os_str(), env)
    }
}
