use ports::{Clock, PathEnv};
use std::path::Path;

use crate::command_from::command_from;
use crate::has_path_separator::has_path_separator;
use crate::pipe_threads::PipeThreads;
use crate::proc_os::ProcOs;
use crate::run_child::run_child;
use crate::spawn_failed::spawn_failed;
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
    run_child(&mut child, cmd, start, clock, os, pipes)
}
