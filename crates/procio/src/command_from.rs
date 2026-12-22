//! `command_from`: the `std::process::Command` a `Cmd` describes, ready to spawn.

use std::ffi::OsStr;
#[cfg(unix)]
use std::os::unix::process::CommandExt;
#[cfg(windows)]
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

use crate::Cmd;

/// `CREATE_SUSPENDED`: the child's main thread does not run until `Tree::start` resumes it. A timed child must be in
/// its job object before it can start a grandchild; assigning a child already running races that.
#[cfg(windows)]
const CREATE_SUSPENDED: u32 = 0x0000_0004;

pub(crate) fn command_from(cmd: &Cmd, program: &OsStr) -> Command {
    let mut command = Command::new(program);
    #[cfg(unix)]
    command.arg0(&cmd.program);
    command.args(&cmd.args);
    if let Some(cwd) = &cmd.cwd {
        command.current_dir(cwd);
    }
    for name in &cmd.env_remove {
        command.env_remove(name);
    }
    command.envs(cmd.env.iter().map(|(name, value)| (name, value)));
    command.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
    #[cfg(unix)]
    if cmd.timeout.is_some() {
        command.process_group(0);
    }
    #[cfg(windows)]
    if cmd.timeout.is_some() {
        command.creation_flags(CREATE_SUSPENDED);
    }
    command
}
