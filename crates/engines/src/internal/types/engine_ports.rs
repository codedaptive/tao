#[derive(Clone, Copy)]
pub struct EnginePorts<'a> {
    pub repo: &'a dyn ports::Repo,
    pub files: &'a dyn ports::Files,
    pub processes: &'a dyn ports::Processes,
    pub env: &'a ports::PathEnv,
    pub memo: &'a crate::ProbeMemo,
    pub vars: &'a crate::EnvVars,
    pub jobs: Option<usize>,
    pub worker_runs: Option<&'a std::sync::Mutex<Vec<(rules::Engine, crate::WorkerBound)>>>,
}
