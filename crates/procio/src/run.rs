//! `run`: start a program, feed its stdin, capture both outputs, wait for its exit.
//!
//! No sibling unit tests: any test of `run` starts a process, which a unit test may not, so the runner is
//! proved by the integration tests in `tests/run.rs` on unix and `tests/run_windows.rs` on Windows. Its parts
//! (`command_from`, `effective_path`, `has_path_separator`, `names_to_try`, `spawn_error`, `spawn_reader`,
//! `spawn_writer`, `wait_deadline`, `which`) each have their own unit tests; `tree`, `tree_start` and `tree_kill`
//! (`tests/run.rs` on unix, `tests/run_windows.rs` on Windows) and `win32` (`tests/run_windows.rs`) end a timed
//! child's tree and are proved by those integration tests.

use std::env;
use std::io;
use std::process::{Child, ExitStatus};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

use crate::command_from::command_from;
use crate::effective_path::effective_path;
use crate::has_path_separator::has_path_separator;
use crate::spawn_error::spawn_error;
use crate::spawn_reader::spawn_reader;
use crate::spawn_writer::spawn_writer;
use crate::tree::Tree;
use crate::wait_deadline::wait_deadline;
use crate::which::which_in;
use crate::{Cmd, Output, ProcError};

/// Runs `cmd` to its end. Any exit code is `Ok`: a non-zero exit is the program's answer, not an error.
/// The stdin writer and both output readers start before the wait, so no pipe can fill and block the child.
/// Without a timeout, `run` waits for the child's exit, then for both readers and the stdin writer, which end when
/// every holder of the pipes (a grandchild too) has closed them. With one, the timeout bounds all of that, counted
/// from before the spawn, and a timed child runs inside a tree `run` ends with it (its process group on unix, a job
/// object on Windows): a grandchild holding a pipe open cannot keep `run` past it.
/// A bare program name is resolved once to a full path on the `Cmd`'s effective PATH (absolute entries only; on
/// Windows with PATHEXT's extensions) and only that path is spawned, so the OS never searches for the name (Windows
/// would search the working folder and append `.exe`). A name not found there is `NotFound` without a spawn.
pub fn run(cmd: &Cmd) -> Result<Output, ProcError> {
    let start = Instant::now();
    let found = which_in(&cmd.program, effective_path(cmd, env::var_os("PATH").as_deref()).as_deref());
    let program = match (has_path_separator(&cmd.program), &found) {
        (false, Some(path)) => path.as_os_str(),
        (false, None) => return Err(ProcError::NotFound { program: cmd.program.clone() }),
        _ => cmd.program.as_os_str(),
    };
    let mut child = command_from(cmd, program)
        .spawn()
        .map_err(|io| spawn_error(&cmd.program, io, found.is_some()))?;
    // A timed child never runs outside its tree: if the tree cannot be made, the child (on Windows still suspended)
    // is killed and reaped and the failure is `Spawn`. The tree drops at every return; on Windows that closes the job.
    let tree = match cmd.timeout {
        None => None,
        Some(_) => Some(Tree::start(&child).map_err(|io| {
            stop(&mut child, None);
            spawn_failed(cmd, io)
        })?),
    };
    let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        stop(&mut child, tree.as_ref());
        return Err(spawn_failed(cmd, io::Error::other("a standard stream was not piped")));
    };
    let writer = spawn_writer(stdin, cmd.stdin.clone());
    let out = spawn_reader(stdout);
    let err = spawn_reader(stderr);
    // On an error the three handles drop unjoined and the output read so far is dropped with them. The threads end
    // once the pipes close: with a timeout, the child's tree has just been killed, which closes them unless a process
    // left the tree (on unix, its group) or the kill failed; otherwise when the last holder (a grandchild too) closes
    // them.
    let status = match cmd.timeout {
        None => wait(&mut child, cmd, tree.as_ref())?,
        Some(after) => {
            let pipes_done = || out.is_finished() && err.is_finished() && writer.is_finished();
            let left = after.saturating_sub(start.elapsed());
            wait_bounded(&mut child, cmd, tree.as_ref(), after, left, pipes_done)?
        }
    };
    let stdout = joined(out).map_err(|io| spawn_failed(cmd, io))?;
    let stderr = joined(err).map_err(|io| spawn_failed(cmd, io))?;
    joined(writer).map_err(|io| spawn_failed(cmd, io))?;
    Ok(Output { code: status.code(), stdout, stderr })
}

/// The child's exit status, waiting for as long as it runs. On a wait error the child is killed and reaped before
/// the error is returned.
fn wait(child: &mut Child, cmd: &Cmd, tree: Option<&Tree>) -> Result<ExitStatus, ProcError> {
    child.wait().map_err(|io| {
        stop(child, tree);
        spawn_failed(cmd, io)
    })
}

/// The child's exit status once it has exited and `pipes_done` says the pipe threads have ended, waiting at most
/// `left` for both. The status is kept from the first poll that gives it, so later polls only wait on the pipes.
/// On a timeout (reported with the caller's `after`) or a poll error the child is stopped before the error is
/// returned.
fn wait_bounded(
    child: &mut Child,
    cmd: &Cmd,
    tree: Option<&Tree>,
    after: Duration,
    left: Duration,
    pipes_done: impl Fn() -> bool,
) -> Result<ExitStatus, ProcError> {
    let mut status = None;
    let poll = || -> io::Result<Option<ExitStatus>> {
        if status.is_none() {
            status = child.try_wait()?;
        }
        Ok(status.filter(|_| pipes_done()))
    };
    let error = match wait_deadline(poll, left) {
        Ok(Some(status)) => return Ok(status),
        Ok(None) => ProcError::TimedOut { program: cmd.program.clone(), after },
        Err(io) => spawn_failed(cmd, io),
    };
    stop(child, tree);
    Err(error)
}

/// Kills and reaps the child, its tree first when it has one. The order matters on unix: an unreaped child keeps its
/// pid, and so its group id, from being reused before the group is killed. Every result is dropped: this runs only on
/// a path that is returning an error of its own, and the child may have exited already.
fn stop(child: &mut Child, tree: Option<&Tree>) {
    if let Some(tree) = tree {
        tree.kill();
    }
    let _ = child.kill();
    let _ = child.wait();
}

/// A pipe thread's result; a thread that panicked becomes an io error.
fn joined<T>(handle: JoinHandle<io::Result<T>>) -> io::Result<T> {
    handle.join().unwrap_or_else(|_| Err(io::Error::other("a pipe thread panicked")))
}

fn spawn_failed(cmd: &Cmd, io: io::Error) -> ProcError {
    ProcError::Spawn { program: cmd.program.clone(), io }
}
