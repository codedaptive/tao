// codechi:test zut
use super::repo_error::repo_error;
use ccvcslib::{Stop, VcsError, VcsFailure};
use ports::RepoError;

#[test]
fn maps_repo_error() {
    for (input, expected) in [
        (VcsError::NotAWorkingCopy, RepoError::NotAWorkingCopy),
        (
            VcsError::Stopped { stop: Stop::Cancelled, locks_left: vec![] },
            RepoError::Stopped { message: "stopped: cancelled".into() },
        ),
        (
            VcsError::Stopped { stop: Stop::DeadlinePassed, locks_left: vec!["lock".into()] },
            RepoError::Stopped { message: "stopped: deadline passed; lock files left: lock".into() },
        ),
        (VcsError::Unavailable, RepoError::Unavailable),
        (
            VcsError::Failed(VcsFailure { message: "bad ref".into(), exit_status: Some(128) }),
            RepoError::Failed { message: "bad ref".into(), exit_status: Some(128) },
        ),
        (
            VcsError::Failed("invalid".into()),
            RepoError::Failed { message: "invalid".into(), exit_status: None },
        ),
    ] {
        assert_eq!(repo_error(input), expected);
    }
}
