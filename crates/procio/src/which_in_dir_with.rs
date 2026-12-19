use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::first_in_dir::first_in_dir;
use crate::has_path_separator::has_path_separator;
use crate::names_to_try::names_to_try;
use crate::pathext::pathext;
use ports::PathEnv;

pub(crate) fn which_in_dir_with(dir: &Path, name: &OsStr, env: &PathEnv) -> Option<PathBuf> {
    if !dir.is_absolute() || name.is_empty() || has_path_separator(name) {
        return None;
    }
    first_in_dir(dir, &names_to_try(name, pathext(env)))
}
