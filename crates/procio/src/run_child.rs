use crate::child_process::ChildProcess;
use crate::joined_outcome::joined_outcome;
use crate::pipe_threads::PipeThreads;
use crate::proc_os::ProcOs;
use crate::spawn_failed::spawn_failed;
use crate::stopped::stopped;
use crate::timed_tree::timed_tree;
use crate::tree::Tree;
use crate::wait_bounded::wait_bounded;
use crate::wait_child::wait_child;
use crate::{Cmd, Output, ProcError};
use ports::Clock;
use std::io;
use std::thread::JoinHandle;
use std::time::Duration;

pub(crate) fn run_child<C: ChildProcess>(
    child: &mut C,
    cmd: &Cmd,
    start: Duration,
    clock: &impl Clock,
    os: &dyn ProcOs,
    pipes: &impl PipeThreads,
) -> Result<Output, ProcError> {
    let tree = timed_tree(child, cmd, clock, |child| start_tree(os, child))?;
    let Some((stdin, stdout, stderr)) = child.take_pipes() else {
        return Err(stopped(child, tree.as_ref(), cmd, io::Error::other("a standard stream was not piped"), clock));
    };
    let writer = pipes.writer(stdin, cmd.stdin.clone());
    let out = pipes.reader(stdout);
    let err = pipes.reader(stderr);
    let status = match cmd.timeout {
        None => wait_child(child, cmd, tree.as_ref(), clock)?,
        Some(after) => {
            let pipes_done = || out.is_finished() && err.is_finished() && writer.is_finished();
            let left = after.saturating_sub(clock.now().saturating_sub(start));
            wait_bounded(child, cmd, tree.as_ref(), after, left, pipes_done, clock)?
        }
    };
    let stdout = joined(out).map_err(|io| spawn_failed(cmd, io))?;
    let stderr = joined(err).map_err(|io| spawn_failed(cmd, io))?;
    joined(writer).map_err(|io| spawn_failed(cmd, io))?;
    Ok(Output { code: status.code(), stdout, stderr })
}

fn start_tree<'os, C: ChildProcess>(os: &'os dyn ProcOs, child: &C) -> io::Result<Tree<'os>> {
    #[cfg(unix)]
    {
        Tree::start(os, child.id())
    }
    #[cfg(windows)]
    {
        use crate::os_process::OsProcess;

        Tree::start(os, child.id(), OsProcess(child.raw_handle()))
    }
}

fn joined<T>(handle: JoinHandle<io::Result<T>>) -> io::Result<T> {
    joined_outcome(handle.join())
}
