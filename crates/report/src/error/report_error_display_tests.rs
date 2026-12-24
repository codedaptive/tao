// codechi:test zut

use crate::ReportError;
use ports::RepoError;
use std::path::PathBuf;

#[test]
fn vcs_is_prefixed_with_git() {
    let cases = [
        (RepoError::NotAWorkingCopy, "git: not a working copy"),
        (RepoError::Failed { message: "bad".into(), exit_status: Some(128) }, "git: bad"),
        (RepoError::Unavailable, "git: version control unavailable"),
        (RepoError::Stopped { message: "git was stopped by signal 9".into() }, "git: git was stopped by signal 9"),
    ];
    for (vcs, want) in cases {
        assert_eq!(ReportError::Vcs(vcs).to_string(), want);
    }
}

#[test]
fn folder_names_the_folder_and_why() {
    let err = ReportError::Folder { folder: PathBuf::from("/a/b"), why: "not inside the repository at /r".to_string() };
    assert_eq!(err.to_string(), "rule file folder /a/b: not inside the repository at /r");
}
