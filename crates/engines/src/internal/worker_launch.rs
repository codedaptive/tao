use crate::host::Host;
use crate::worker_control::worker_control;
use ports::{Cmd, Output, ProcError};
use rules::Engine;

pub(crate) fn worker_launch<'a>(
    host: &'a Host<'a>,
    engine: Engine,
    base: &mut Cmd,
) -> impl Fn(&Cmd) -> Result<Output, ProcError> + 'a {
    let report = worker_control(host, engine, base).zip(host.ports.worker_runs);
    move |cmd| {
        let result = (host.run)(cmd);
        if let (Some((bound, runs)), Ok(_) | Err(ProcError::TimedOut { .. })) = (&report, &result) {
            runs.lock().unwrap_or_else(|err| err.into_inner()).push((engine, bound.clone()));
        }
        result
    }
}
