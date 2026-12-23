use super::without_dot_dot::without_dot_dot;
use super::FakeProcesses;
use ports::{Cmd, Output, PathEnv, ProcError, Processes};
use program_path::{effective_path, names_to_try, pathext};
use std::ffi::{OsStr, OsString};
use std::path::{Path, PathBuf};

fn has_separator(name: &OsStr) -> bool {
    name.as_encoded_bytes().iter().any(|&byte| std::path::is_separator(char::from(byte)))
}

#[cfg(windows)]
fn same_path(left: &Path, right: &Path) -> bool {
    let mut right = right.components();
    left.components().all(|part| {
        right.next().is_some_and(|other| {
            part.as_os_str().as_encoded_bytes().eq_ignore_ascii_case(other.as_os_str().as_encoded_bytes())
        })
    }) && right.next().is_none()
}

fn entry<'a>(
    processes: &'a FakeProcesses,
    path: &Path,
) -> Option<&'a Option<impl Fn(&Cmd) -> Result<Output, ProcError> + 'static>> {
    #[cfg(windows)]
    return processes.files.iter().find_map(|(key, value)| same_path(key, path).then_some(value));
    #[cfg(not(windows))]
    processes.files.get(path)
}

fn exists(processes: &FakeProcesses, path: &Path) -> bool {
    entry(processes, path).is_some() || processes.files.keys().any(|key| {
        #[cfg(windows)]
        return key.ancestors().skip(1).any(|dir| same_path(dir, path));
        #[cfg(not(windows))]
        key.parent().is_some_and(|dir| dir.starts_with(path))
    })
}

fn executable(processes: &FakeProcesses, path: &Path) -> bool {
    entry(processes, path).is_some_and(|answer| cfg!(not(unix)) || answer.is_some())
}

fn first_in_dir(processes: &FakeProcesses, dir: &Path, names: &[OsString]) -> Option<PathBuf> {
    names.iter().map(|name| dir.join(name)).find(|path| executable(processes, path))
}

impl Processes for FakeProcesses {
    fn run(&self, cmd: &Cmd, env: &PathEnv) -> Result<Output, ProcError> {
        let path = if has_separator(&cmd.program) {
            let spawn = |io| ProcError::Spawn { program: cmd.program.clone(), io };
            let at = program_path::separator_program(
                Path::new(&cmd.program),
                cmd.cwd.as_deref(),
                std::env::current_dir(),
            )
            .map_err(spawn)?;
            let at = without_dot_dot(&at);
            let read = if self.unreadable.iter().any(|folder| at.starts_with(folder) && at != *folder) {
                Err(std::io::Error::from(std::io::ErrorKind::PermissionDenied))
            } else if exists(self, &at) {
                Ok(())
            } else {
                Err(std::io::Error::from(std::io::ErrorKind::NotFound))
            };
            program_path::found(read).map_err(spawn)?.then_some(at)
        } else {
            let search = PathEnv {
                path: effective_path(&cmd.env, &cmd.env_remove, env.path.as_deref()),
                pathext: env.pathext.clone(),
            };
            self.which(&cmd.program, &search)
        }.ok_or_else(|| ProcError::NotFound { program: cmd.program.clone() })?;
        match entry(self, &path) {
            Some(Some(answer)) => answer(cmd),
            _ => Err(ProcError::Spawn {
                program: cmd.program.clone(),
                io: std::io::Error::from(std::io::ErrorKind::PermissionDenied),
            }),
        }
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
