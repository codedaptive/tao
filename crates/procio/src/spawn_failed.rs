use crate::{Cmd, ProcError};
use std::io;

pub(crate) fn spawn_failed(cmd: &Cmd, io: io::Error) -> ProcError {
    ProcError::Spawn { program: cmd.program.clone(), io }
}
