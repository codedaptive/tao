use super::command_line_fits;
use ports::{Cmd, ProcError};

pub(crate) fn too_long(cmd: &Cmd) -> Option<ProcError> {
    if command_line_fits(cmd) {
        return None;
    }
    Some(ProcError::Spawn {
        program: cmd.program.clone(),
        io: std::io::Error::other("the command line exceeds the 32,767-character limit"),
    })
}
