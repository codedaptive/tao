// codechi:test zut
use super::RepoError;

#[test]
fn repo_error_display() {
    for (error, text) in [
        (RepoError::NotAWorkingCopy, "not a working copy"),
        (RepoError::Unavailable, "version control unavailable"),
        (RepoError::Stopped { message: "cancelled".into() }, "version control unavailable"),
        (RepoError::Failed { message: "bad ref".into(), exit_status: Some(128) }, "bad ref"),
    ] {
        assert_eq!(error.to_string(), text, "{error:?}");
    }
}
