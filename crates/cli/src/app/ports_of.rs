pub fn ports_of<'a>(
    vars: engines::EnvVars,
    clock: &'a dyn ports::Clock,
    repo: &'a dyn ports::Repo,
) -> engines::EnginePorts<'a> {
    let vars = Box::leak(Box::new(vars));
    let env = ports::PathEnv {
        path: vars.get("PATH").map(Into::into),
        #[cfg(windows)]
        pathext: vars.get("PATHEXT").map(Into::into),
        #[cfg(not(windows))]
        pathext: None,
    };
    engines::EnginePorts {
        repo,
        files: &host::Disk,
        processes: Box::leak(Box::new(procio::Procio(clock))),
        env: Box::leak(Box::new(env)),
        memo: Box::leak(Box::new(engines::ProbeMemo::default())),
        vars,
        jobs: None,
        worker_runs: None,
    }
}
