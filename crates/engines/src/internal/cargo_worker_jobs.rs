use crate::cargo_config_paths::cargo_config_paths;
use crate::held_or_why::held_or_why;
use crate::host::Host;
use crate::types::env_name_eq;
use ports::Cmd;
use std::ffi::{OsStr, OsString};

pub(crate) fn cargo_worker_jobs(host: &Host, base: &Cmd) -> Option<OsString> {
    let cwd = base.cwd.as_deref()?;
    let env = |name: &str| {
        let set = base.env.iter().rev().find(|(key, _)| env_name_eq(key, name, cfg!(windows)));
        set.map(|(_, value)| value.as_os_str()).or_else(|| host.ports.vars.get(name))
            .and_then(OsStr::to_str).map(String::from)
    };
    for path in cargo_config_paths(cwd, &env, host.ports.files) {
        let table = held_or_why(&path, host.ports.files).ok()??.parse::<toml::Table>().ok()?;
        if let Some(jobs) = table.get("build").and_then(|build| build.get("jobs")) {
            return Some(jobs.as_str().map_or_else(|| jobs.to_string(), String::from).into());
        }
    }
    None
}
