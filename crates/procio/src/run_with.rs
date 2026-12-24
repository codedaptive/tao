use ports::{Clock, PathEnv};
use std::io;
use std::path::Path;
use std::thread::JoinHandle;

use crate::command_from::command_from;
use crate::has_path_separator::has_path_separator;
use crate::joined_outcome::joined_outcome;
use crate::pipe_threads::PipeThreads;
use crate::proc_os::ProcOs;
use crate::spawn_failed::spawn_failed;
use crate::stopped::stopped;
use crate::tree::Tree;
use crate::wait_bounded::wait_bounded;
use crate::wait_child::wait_child;
use crate::which_with::which_with;
use crate::{Cmd, Output, ProcError};

pub(crate) fn run_with(
    cmd: &Cmd,
    env: &PathEnv,
    clock: &impl Clock,
    os: &dyn ProcOs,
    pipes: &impl PipeThreads,
) -> Result<Output, ProcError> {
    let start = clock.now();
    let program = if has_path_separator(&cmd.program) {
        let at = program_path::separator_program(
            Path::new(&cmd.program),
            cmd.cwd.as_deref(),
            std::env::current_dir(),
        )
        .map_err(|io| spawn_failed(cmd, io))?;
        match program_path::found(std::fs::metadata(&at)) {
            Ok(false) => None,
            Ok(true) | Err(_) => Some(at),
        }
    } else {
        let search = PathEnv {
            path: program_path::effective_path(&cmd.env, &cmd.env_remove, env.path.as_deref()),
            pathext: env.pathext.clone(),
        };
        which_with(&cmd.program, &search)
    }
    .ok_or_else(|| ProcError::NotFound { program: cmd.program.clone() })?;
    let mut child = command_from(cmd, program.as_os_str()).spawn().map_err(|io| spawn_failed(cmd, io))?;
    let tree = match cmd.timeout {
        None => None,
        Some(_) => Some(start_tree(os, &child).map_err(|io| stopped(&mut child, None, cmd, io, clock))?),
    };
    let (Some(stdin), Some(stdout), Some(stderr)) = (child.stdin.take(), child.stdout.take(), child.stderr.take())
    else {
        return Err(stopped(&mut child, tree.as_ref(), cmd, io::Error::other("a standard stream was not piped"), clock));
    };
    let writer = pipes.writer(stdin, cmd.stdin.clone());
    let out = pipes.reader(stdout);
    let err = pipes.reader(stderr);
    let status = match cmd.timeout {
        None => wait_child(&mut child, cmd, tree.as_ref(), clock)?,
        Some(after) => {
            let pipes_done = || out.is_finished() && err.is_finished() && writer.is_finished();
            let left = after.saturating_sub(clock.now().saturating_sub(start));
            wait_bounded(&mut child, cmd, tree.as_ref(), after, left, pipes_done, clock)?
        }
    };
    let stdout = joined(out).map_err(|io| spawn_failed(cmd, io))?;
    let stderr = joined(err).map_err(|io| spawn_failed(cmd, io))?;
    joined(writer).map_err(|io| spawn_failed(cmd, io))?;
    Ok(Output { code: status.code(), stdout, stderr })
}

fn start_tree<'os>(os: &'os dyn ProcOs, child: &std::process::Child) -> io::Result<Tree<'os>> {
    #[cfg(unix)]
    {
        Tree::start(os, child.id())
    }
    #[cfg(windows)]
    {
        use crate::os_process::OsProcess;
        use std::os::windows::io::AsRawHandle;

        Tree::start(os, child.id(), OsProcess(child.as_raw_handle() as usize))
    }
}

fn joined<T>(handle: JoinHandle<io::Result<T>>) -> io::Result<T> {
    joined_outcome(handle.join())
}
