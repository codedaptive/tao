use super::RepoError;
use std::fmt;

impl fmt::Display for RepoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::NotAWorkingCopy => "not a working copy",
            Self::Unavailable | Self::Stopped { .. } => "version control unavailable",
            Self::Failed { message, .. } => message,
        })
    }
}
