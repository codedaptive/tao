use crate::child_process::ChildProcess;
use crate::spawn_failed::spawn_failed;
use crate::stop::stop;
use crate::tree::Tree;
use crate::{Cmd, ProcError};
use ports::Clock;
use std::io;

pub(crate) fn stopped(
    child: &mut impl ChildProcess,
    tree: Option<&Tree>,
    cmd: &Cmd,
    io: io::Error,
    clock: &impl Clock,
) -> ProcError {
    stop(child, tree, clock);
    spawn_failed(cmd, io)
}
