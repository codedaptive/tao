use crate::cargo_worker_jobs::cargo_worker_jobs;
use crate::host::Host;
use crate::pylint_worker_jobs::pylint_worker_jobs;
use crate::types::env_name_eq;
use crate::var_names::{CARGO_BUILD_JOBS, MYPY_NUM_WORKERS, PARALLEL_PROCESSOR_COUNT};
use crate::worker_argv::worker_argv;
use crate::worker_count::worker_count;
use crate::worker_env::worker_env;
use crate::worker_flag::worker_flag;
use crate::worker_flag_supported::worker_flag_supported;
use crate::worker_runtime::worker_runtime;
use crate::WorkerBound;
use ports::Cmd;
use rules::Engine;
use std::ffi::OsString;

pub(crate) fn worker_control(host: &Host, engine: Engine, base: &mut Cmd) -> Option<WorkerBound> {
    let jobs = host.ports.jobs?;
    worker_runtime(base, host.ports.vars, engine, jobs);
    let value = match engine {
        Engine::Clippy => caller_env(host, base, CARGO_BUILD_JOBS, jobs)
            .or_else(|| cargo_worker_jobs(host, base))
            .unwrap_or_else(|| worker_env(base, host.ports.vars, CARGO_BUILD_JOBS, jobs)),
        Engine::Rubocop => worker_env(base, host.ports.vars, PARALLEL_PROCESSOR_COUNT, jobs),
        _ => return Some(flagged(host, engine, base, jobs)),
    };
    Some(worker_count(engine, &value, jobs))
}

fn flagged(host: &Host, engine: Engine, base: &mut Cmd, jobs: usize) -> WorkerBound {
    let Some((flag, probe)) = worker_flag(engine) else {
        return WorkerBound::Unbounded("no numeric worker control".to_string());
    };
    let (argument, separator) = worker_argv(&base.args, flag);
    if let Some(value) = argument.or_else(|| match engine {
        Engine::Mypy => caller_env(host, base, MYPY_NUM_WORKERS, jobs),
        Engine::Pylint => pylint_worker_jobs(host, base),
        _ => None,
    }) {
        return worker_count(engine, &value, jobs);
    }
    if probe.is_some_and(|probe| !worker_flag_supported(host, engine, base, flag, probe)) {
        return WorkerBound::Unbounded(format!("the engine offers no {flag} control"));
    }
    let count = OsString::from(jobs.to_string());
    base.args.splice(separator..separator, [OsString::from(flag), count.clone()]);
    worker_count(engine, &count, jobs)
}

fn caller_env(host: &Host, base: &mut Cmd, name: &str, jobs: usize) -> Option<OsString> {
    (base.env.iter().any(|(key, _)| env_name_eq(key, name, cfg!(windows))) || host.ports.vars.get(name).is_some())
        .then(|| worker_env(base, host.ports.vars, name, jobs))
}
