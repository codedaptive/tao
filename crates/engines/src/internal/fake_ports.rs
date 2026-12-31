use crate::{EnginePorts, EnvVars, ProbeMemo};
use ports::PathEnv;
use ports_fakes::{FakeFiles, FakeProcesses, FakeRepo};

pub(crate) fn fake_ports() -> EnginePorts<'static> {
    EnginePorts {
        repo: Box::leak(Box::new(FakeRepo::new())),
        files: Box::leak(Box::new(FakeFiles::new())),
        processes: Box::leak(Box::new(FakeProcesses::new())),
        env: Box::leak(Box::new(PathEnv::default())),
        memo: Box::leak(Box::new(ProbeMemo::default())),
        vars: Box::leak(Box::new(EnvVars::default())),
        jobs: None,
        worker_runs: None,
    }
}
