use std::sync::LazyLock;

static GIT: LazyLock<repo_git::GitRepo> = LazyLock::new(repo_git::GitRepo::default);
static PROCIO: LazyLock<procio::Procio<host::SystemClock>> =
    LazyLock::new(|| procio::Procio(host::SystemClock::new()));

pub(crate) fn ports_of(vars: engines::EnvVars) -> engines::EnginePorts<'static> {
    let vars = Box::leak(Box::new(vars));
    let env = ports::PathEnv {
        path: vars.get("PATH").map(Into::into),
        #[cfg(windows)]
        pathext: vars.get("PATHEXT").map(Into::into),
        #[cfg(not(windows))]
        pathext: None,
    };
    engines::EnginePorts {
        repo: &*GIT,
        files: &host::Disk,
        processes: &*PROCIO,
        env: Box::leak(Box::new(env)),
        memo: Box::leak(Box::new(engines::ProbeMemo::default())),
        vars,
    }
}
