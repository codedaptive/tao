use crate::child_process::ChildProcess;
use crate::spawn_failed::spawn_failed;
use crate::stop::stop;
use crate::tree::Tree;
use crate::wait_deadline::wait_deadline;
use crate::{Cmd, ProcError};
use ports::Clock;
use std::io;
use std::process::ExitStatus;
use std::time::Duration;

pub(crate) fn wait_bounded(
    child: &mut impl ChildProcess,
    cmd: &Cmd,
    tree: Option<&Tree>,
    after: Duration,
    left: Duration,
    pipes_done: impl Fn() -> bool,
    clock: &impl Clock,
) -> Result<ExitStatus, ProcError> {
    let mut status = None;
    let poll = || -> io::Result<Option<ExitStatus>> {
        if status.is_none() {
            status = child.try_wait()?;
        }
        Ok(status.filter(|_| pipes_done()))
    };
    let error = match wait_deadline(poll, left, clock) {
        Ok(Some(status)) => return Ok(status),
        Ok(None) => ProcError::TimedOut { program: cmd.program.clone(), after },
        Err(io) => spawn_failed(cmd, io),
    };
    stop(child, tree, clock);
    Err(error)
}
