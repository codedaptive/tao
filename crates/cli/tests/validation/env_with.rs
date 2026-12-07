//! The environment of an acceptance case that sets variables of its own: `cctao_env` with the case's variables set
//! over it.

use std::path::Path;

use crate::cctao_env::cctao_env;

/// `cctao_env(path, home)` with each entry whose name `vars` gives dropped, then `vars` appended.
pub fn env_with(path: Option<&str>, home: &Path, vars: &[(String, String)]) -> Vec<(String, String)> {
    let mut env: Vec<(String, String)> =
        cctao_env(path, home).into_iter().filter(|(k, _)| !vars.iter().any(|(key, _)| key == k)).collect();
    env.extend(vars.iter().cloned());
    env
}
