use std::env;
use std::ffi::OsStr;
use std::path::PathBuf;

use crate::first_in_dir::first_in_dir;
use crate::has_path_separator::has_path_separator;
use crate::is_executable::is_executable;
use crate::names_to_try::names_to_try;
use crate::pathext::pathext;
use ports::PathEnv;

pub(crate) fn which_with(program: &OsStr, env: &PathEnv) -> Option<PathBuf> {
    if program.is_empty() {
        return None;
    }
    if has_path_separator(program) {
        let path = PathBuf::from(program);
        return is_executable(&path).then_some(path);
    }
    let names = names_to_try(program, pathext(env));
    env::split_paths(env.path.as_ref()?)
        .filter(|dir| dir.is_absolute())
        .find_map(|dir| first_in_dir(&dir, &names))
}
