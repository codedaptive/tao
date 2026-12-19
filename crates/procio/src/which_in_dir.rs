use std::ffi::OsStr;
use std::path::{Path, PathBuf};

use crate::process_path_env::process_path_env;
use crate::which_in_dir_with::which_in_dir_with;

pub fn which_in_dir(dir: &Path, name: &OsStr) -> Option<PathBuf> {
    which_in_dir_with(dir, name, &process_path_env())
}
