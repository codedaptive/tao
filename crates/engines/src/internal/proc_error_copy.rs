use ports::ProcError;
use std::io;

pub(crate) fn proc_error_copy(err: &ProcError) -> ProcError {
    match err {
        ProcError::NotFound { program } => ProcError::NotFound { program: program.clone() },
        ProcError::Spawn { program, io: why } => {
            ProcError::Spawn { program: program.clone(), io: io::Error::new(why.kind(), why.to_string()) }
        }
        ProcError::TimedOut { program, after } => ProcError::TimedOut { program: program.clone(), after: *after },
    }
}
