use std::sync::LazyLock;
use std::time::Duration;

static GIT: LazyLock<repo_git::GitRepo> = LazyLock::new(repo_git::GitRepo::default);

struct BorrowedClock<'a>(&'a dyn ports::Clock);

impl ports::Clock for BorrowedClock<'_> {
    fn now(&self) -> Duration {
        self.0.now()
    }

    fn sleep(&self, period: Duration) {
        self.0.sleep(period)
    }

    fn wall_secs(&self) -> u64 {
        self.0.wall_secs()
    }
}

pub fn ports_of<'a>(vars: engines::EnvVars, clock: &'a dyn ports::Clock) -> engines::EnginePorts<'a> {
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
        processes: Box::leak(Box::new(procio::Procio(BorrowedClock(clock)))),
        env: Box::leak(Box::new(env)),
        memo: Box::leak(Box::new(engines::ProbeMemo::default())),
        vars,
    }
}
