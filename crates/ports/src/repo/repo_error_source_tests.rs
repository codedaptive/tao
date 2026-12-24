// codechi:test zut
use super::RepoError;

#[test]
fn repo_error_has_no_source() {
    for error in [
        RepoError::NotAWorkingCopy,
        RepoError::Unavailable,
        RepoError::Stopped { message: "stopped: deadline passed".into() },
        RepoError::Failed { message: "bad ref".into(), exit_status: Some(128) },
    ] {
        assert!(std::error::Error::source(&error).is_none(), "{error:?}");
    }
}
