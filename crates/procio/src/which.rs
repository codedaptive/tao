use std::ffi::OsStr;
use std::path::PathBuf;

use crate::process_path_env::process_path_env;
use crate::which_with::which_with;

pub fn which(program: impl AsRef<OsStr>) -> Option<PathBuf> {
    which_with(program.as_ref(), &process_path_env())
}
