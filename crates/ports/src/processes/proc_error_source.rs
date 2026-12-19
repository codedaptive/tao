
use std::error::Error;

use crate::ProcError;

impl Error for ProcError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ProcError::Spawn { io, .. } => Some(io),
            ProcError::NotFound { .. } | ProcError::TimedOut { .. } => None,
        }
    }
}
