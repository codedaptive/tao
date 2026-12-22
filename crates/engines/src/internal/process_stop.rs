use crate::types::Stop;
use ports::ProcError;

pub(crate) fn process_stop(err: ProcError) -> Stop {
    match err {
        ProcError::NotFound { program } => Stop::NotOnPath { program: program.to_string_lossy().into_owned() },
        other => Stop::Failed { code: None, stderr: other.to_string() },
    }
}
