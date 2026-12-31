use crate::types::env_name_eq;
use crate::EnvVars;
use ports::Cmd;
use std::ffi::{OsStr, OsString};

pub(crate) fn worker_env(base: &mut Cmd, vars: &EnvVars, name: &str, jobs: usize) -> OsString {
    let set = base.env.iter().rev().find(|(key, _)| env_name_eq(key, name, cfg!(windows)));
    if let Some((_, value)) = set {
        return value.clone();
    }
    let value = vars.get(name).map_or_else(|| OsString::from(jobs.to_string()), OsStr::to_os_string);
    base.env.push((OsString::from(name), value.clone()));
    value
}
