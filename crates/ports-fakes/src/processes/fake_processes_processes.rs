use super::FakeProcesses;
use ports::{Cmd, Output, PathEnv, ProcError, Processes};
use program_path::{effective_path, names_to_try, pathext};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

fn has_separator(name: &OsStr) -> bool {
    name.as_encoded_bytes().iter().any(|&byte| std::path::is_separator(char::from(byte)))
}

fn executable(processes: &FakeProcesses, path: &Path) -> bool {
    processes.files.get(path).is_some_and(Option::is_some)
}

fn first_in_dir(processes: &FakeProcesses, dir: &Path, names: &[OsString]) -> Option<PathBuf> {
    names.iter().map(|name| dir.join(name)).find(|path| executable(processes, path))
}

impl Processes for FakeProcesses {
    fn run(&self, cmd: &Cmd, env: &PathEnv) -> Result<Output, ProcError> {
        let search = PathEnv {
            path: effective_path(&cmd.env, &cmd.env_remove, env.path.as_deref()),
            pathext: env.pathext.clone(),
        };
        let answer = self.which(&cmd.program, &search)
            .and_then(|path| self.files.get(&path))
            .and_then(Option::as_ref)
            .ok_or_else(|| ProcError::NotFound { program: cmd.program.clone() })?;
        answer(cmd)
    }

    fn which(&self, program: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        if program.is_empty() {
            return None;
        }
        if has_separator(program) {
            let path = PathBuf::from(program);
            return executable(self, &path).then_some(path);
        }
        let names = names_to_try(program, pathext(env.pathext.as_deref()));
        std::env::split_paths(env.path.as_ref()?)
            .filter(|dir| dir.is_absolute())
            .find_map(|dir| first_in_dir(self, &dir, &names))
    }

    fn which_in_dir(&self, dir: &Path, name: &OsStr, env: &PathEnv) -> Option<PathBuf> {
        if !dir.is_absolute() || name.is_empty() || has_separator(name) {
            return None;
        }
        first_in_dir(self, dir, &names_to_try(name, pathext(env.pathext.as_deref())))
    }
}
