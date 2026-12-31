use engines::{EnginePorts, EnvVars, ProbeMemo};
use ports::PathEnv;
use std::env::var_os;

pub(crate) fn disk_ports() -> EnginePorts<'static> {
    EnginePorts {
        repo: Box::leak(Box::new(repo_git::GitRepo::default())),
        files: Box::leak(Box::new(host::Disk)),
        processes: Box::leak(Box::new(procio::Procio(host::SystemClock::default()))),
        env: Box::leak(Box::new(PathEnv {
            path: var_os("PATH"),
            pathext: if cfg!(windows) { var_os("PATHEXT") } else { None },
        })),
        memo: Box::leak(Box::new(ProbeMemo::default())),
        vars: Box::leak(Box::new(EnvVars(std::env::vars_os().collect()))),
        jobs: None,
        worker_runs: None,
    }
}
