use std::sync::LazyLock;

static GIT: LazyLock<repo_git::GitRepo> = LazyLock::new(repo_git::GitRepo::default);
static ENV: LazyLock<ports::PathEnv> = LazyLock::new(|| ports::PathEnv {
    path: std::env::var_os("PATH"),
    #[cfg(windows)]
    pathext: std::env::var_os("PATHEXT"),
    #[cfg(not(windows))]
    pathext: None,
});

pub(crate) fn real_ports() -> engines::EnginePorts<'static> {
    engines::EnginePorts {
        repo: &*GIT,
        files: &host::Disk,
        processes: &procio::Procio,
        env: &ENV,
        memo: Box::leak(Box::new(engines::ProbeMemo::default())),
    }
}
