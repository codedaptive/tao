use ccvcslib::VcsError;
use ports::RepoError;

pub(super) fn repo_error(error: VcsError) -> RepoError {
    match error {
        VcsError::NotAWorkingCopy => RepoError::NotAWorkingCopy,
        VcsError::Stopped { .. } => RepoError::Stopped { message: error.to_string() },
        VcsError::Unavailable => RepoError::Unavailable,
        VcsError::Failed(failure) => RepoError::Failed {
            message: failure.to_string(),
            exit_status: failure.exit_status,
        },
    }
}
