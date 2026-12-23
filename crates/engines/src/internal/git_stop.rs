use crate::types::Stop;
use crate::EnginePorts;
use ports::RepoError;
use std::ffi::OsStr;

pub(crate) fn git_stop(err: RepoError, ports: EnginePorts<'_>) -> Stop {
    match err {
        RepoError::Unavailable if ports.processes.which(OsStr::new("git"), ports.env).is_none() => {
            Stop::NotOnPath { program: "git".into() }
        }
        RepoError::Unavailable | RepoError::NotAWorkingCopy => Stop::Failed { code: None, stderr: err.to_string() },
        RepoError::Failed { message, exit_status } => Stop::Failed { code: exit_status, stderr: message },
        RepoError::Stopped { message } => Stop::Failed { code: None, stderr: message },
    }
}
