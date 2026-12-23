// codechi:test zut
use super::repo_error::repo_error;
use ccvcslib::{Stop, VcsError, VcsFailure};
use ports::RepoError;

#[test]
fn maps_repo_error() {
    let mut signalled = VcsFailure::new("fatal: x", None);
    signalled.args = vec!["cat-file".into(), "--batch".into()];
    signalled.signal = Some(9);
    let mut silent = VcsFailure::new("", None);
    silent.args = vec!["status".into()];
    silent.signal = Some(15);
    for (input, expected) in [
        (
            VcsError::Failed(signalled),
            RepoError::Failed {
                message: "fatal: x; git cat-file --batch was stopped by signal 9".into(),
                exit_status: None,
            },
        ),
        (
            VcsError::Failed(silent),
            RepoError::Failed {
                message: "git status was stopped by signal 15".into(),
                exit_status: None,
            },
        ),
        (VcsError::NotAWorkingCopy, RepoError::NotAWorkingCopy),
        (
            VcsError::Stopped { stop: Stop::Cancelled, locks_left: vec![] },
            RepoError::Stopped { message: "stopped: cancelled".into() },
        ),
        (
            VcsError::Stopped { stop: Stop::DeadlinePassed, locks_left: vec!["lock".into()] },
            RepoError::Stopped {
                message: "stopped: deadline passed; lock files left: lock".into(),
            },
        ),
        (VcsError::Unavailable, RepoError::Unavailable),
        (
            VcsError::Failed(VcsFailure::new("bad ref", Some(128))),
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
