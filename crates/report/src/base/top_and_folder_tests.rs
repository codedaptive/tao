// codechi:test zut
use crate::ReportError;
use ports::{FileError, Oid, RepoError};
use ports_fakes::{FakeFiles, FakeRepo, FilesOp, RepoCall};
use rules::RuleFile;
use std::path::Path;

#[test]
fn top_and_folder_errors() {
    let top = Path::new("repo");
    let rules = RuleFile::new(top.join("kit"));
    let error = RepoError::Stopped { message: "top lookup stopped".into() };
    let failed = FakeRepo::new().with_failure(RepoCall::Top, error.clone());
    match super::top_and_folder(&rules, top, &failed, &FakeFiles::new()) {
        Err(ReportError::Vcs(actual)) => assert_eq!(actual, error),
        other => panic!("expected a top lookup error, got {other:?}"),
    }

    let repo = FakeRepo::new().with_copy(top.to_owned(), Oid("head".into()), vec![], vec![], vec![], vec![]);
    for (folder, failure, expected) in [
        (top.join("kit"), Some((1, FileError::NotAFolder)), "not a folder"),
        (top.join("kit"), Some((2, FileError::NotFound)), "cannot resolve the repository top repo: no such file or folder"),
        ("outside".into(), None, "not inside the repository at repo"),
    ] {
        let files = FakeFiles::new().with_folder(top).with_folder(&folder);
        let files = match failure {
            Some((n, error)) => files.with_failing_call(FilesOp::ResolveDir, n, error),
            None => files,
        };
        let rules = RuleFile::new(folder);
        match super::top_and_folder(&rules, top, &repo, &files) {
            Err(ReportError::Folder { folder, why }) => {
                assert_eq!(folder, rules.folder, "{expected}");
                assert_eq!(why, expected);
            }
            other => panic!("expected {expected}, got {other:?}"),
        }
    }
}
