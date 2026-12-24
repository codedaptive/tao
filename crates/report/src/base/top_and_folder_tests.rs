// codechi:test zut
use crate::ReportError;
use ports::{FileError, Oid, RepoError};
use ports_fakes::{FakeFiles, FakeRepo, FilesOp, RepoCall};
use rules::RuleFile;
use std::path::{Path, PathBuf};

fn check_folder(top: &str, folder: &str, files: &FakeFiles, expected: Result<(&str, &str), &str>) {
    let repo = FakeRepo::new().with_copy(PathBuf::from(top), Oid("head".into()), vec![], vec![], vec![], vec![]);
    let rules = RuleFile::new(folder.into());
    match (super::top_and_folder(&rules, Path::new(top), &repo, files), expected) {
        (Ok(actual), Ok((root, relative))) => {
            assert_eq!(actual, (PathBuf::from(root), PathBuf::from(relative)), "top={top}, folder={folder}");
        }
        (Err(ReportError::Folder { folder: actual, why }), Err(reason)) => {
            assert_eq!(actual, rules.folder, "{reason}");
            assert_eq!(why, reason, "top={top}, folder={folder}");
        }
        (actual, wanted) => panic!("top={top}, folder={folder}: expected {wanted:?}, got {actual:?}"),
    }
}

#[test]
fn top_and_folder_gives_the_top_as_the_repo_gives_it_and_the_folder_below_it() {
    for (files, folder, expected) in [
        (FakeFiles::new().with_folder("repo/kit"), "repo/kit", ("repo", "kit")),
        (FakeFiles::new().with_folder("repo"), "repo", ("repo", "")),
        (FakeFiles::new().with_link("repo", "elsewhere").with_folder("elsewhere/kit"), "repo/kit", ("repo", "kit")),
    ] {
        check_folder("repo", folder, &files, Ok(expected));
    }
}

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

    for (top, folder, failure, expected) in [
        ("repo", "repo/kit", Some((1, FileError::NotAFolder)), "not a folder"),
        ("repo", "repo/kit", Some((2, FileError::NotFound)), "cannot resolve the repository top repo: no such file or folder"),
        ("repo", "outside", None, "not inside the repository at repo"),
        ("repo", "repox/a", None, "not inside the repository at repo"),
        ("repo/sub", "repo", None, "not inside the repository at repo/sub"),
    ] {
        let files = FakeFiles::new().with_folder(top).with_folder(folder);
        let files = match failure {
            Some((n, error)) => files.with_failing_call(FilesOp::ResolveDir, n, error),
            None => files,
        };
        check_folder(top, folder, &files, Err(expected));
    }
}

#[cfg(windows)]
#[test]
fn windows_path_forms_are_compared_by_prefix_kind() {
    for (top, folder, expected) in [
        (r"\\?\C:\repo", r"\\?\C:\repo", Ok((r"\\?\C:\repo", ""))),
        (r"\\?\C:\repo", r"\\?\C:\repo\crates\x", Ok((r"\\?\C:\repo", r"crates\x"))),
        ("C:/repo", r"\\?\C:\repo\crates\x", Err("not inside the repository at C:/repo")),
    ] {
        let files = FakeFiles::new().with_folder(top).with_folder(folder);
        check_folder(top, folder, &files, expected);
    }
}
