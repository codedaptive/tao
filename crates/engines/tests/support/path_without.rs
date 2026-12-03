//! `path_without`: a PATH value with every folder that holds one program left out.

use std::ffi::{OsStr, OsString};

/// `path` without the folders where `procio` would find `program` (on Windows through PATHEXT, so `eslint.cmd`
/// counts), joined with the platform's separator. The other folders keep their order.
pub fn path_without(path: &OsStr, program: &str) -> OsString {
    std::env::join_paths(
        std::env::split_paths(path).filter(|dir| procio::which_in_dir(dir, OsStr::new(program)).is_none()),
    )
    .unwrap()
}
