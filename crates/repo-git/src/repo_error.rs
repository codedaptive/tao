use ccvcslib::VcsError;
use ports::RepoError;

pub(super) fn repo_error(error: VcsError) -> RepoError {
    match error {
        VcsError::NotAWorkingCopy => RepoError::NotAWorkingCopy,
        VcsError::Stopped { .. } | VcsError::Unavailable => RepoError::Unavailable,
        VcsError::Failed(failure) => RepoError::Failed {
            message: failure.message,
            exit_status: failure.exit_status,
        },
    }
}
