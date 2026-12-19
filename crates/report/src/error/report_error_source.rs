use crate::ReportError;
use std::error::Error;

impl Error for ReportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            ReportError::Vcs(err) => Some(err),
            ReportError::Folder { .. } => None,
        }
    }
}
