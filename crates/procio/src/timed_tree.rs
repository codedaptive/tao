use crate::child_process::ChildProcess;
use crate::stopped::stopped;
use crate::tree::Tree;
use crate::{Cmd, ProcError};
use ports::Clock;
use std::io;

pub(crate) fn timed_tree<'os, C: ChildProcess>(
    child: &mut C,
    cmd: &Cmd,
    clock: &impl Clock,
    start: impl FnOnce(&C) -> io::Result<Tree<'os>>,
) -> Result<Option<Tree<'os>>, ProcError> {
    match cmd.timeout {
        None => Ok(None),
        Some(_) => start(child).map(Some).map_err(|io| stopped(child, None, cmd, io, clock)),
    }
}
