// codechi:test zut
use super::make_folder::make_folder;
use ports::{FileError, Files, Repo, RepoError};
use ports_fakes::{FakeFiles, FakeRepo, FilesOp, RepoCall};
use std::path::Path;

#[test]
fn make_folder_rows() {
    let temp = Path::new(if cfg!(windows) { r"C:\" } else { "/" }).join("fake-temp");
    let holder = temp.join("cctao-baseline-0");
    let case = holder.join("cctao-baseline-case");
    let rows = [
        ("first name free", {
            let files = FakeFiles::new();
            let repo = FakeRepo::new().with_folder(case.clone());
            make_folder(&files, &repo).is_ok_and(|folder| folder == case)
                && files.list(&case).is_ok()
                && repo.top(&case) == Ok(case.clone())
        }),
        ("taken name", {
            let files = FakeFiles::new().with_folder(&holder);
            let next = temp.join("cctao-baseline-1").join("cctao-baseline-case");
            let repo = FakeRepo::new().with_folder(next.clone());
            make_folder(&files, &repo).is_ok_and(|folder| folder == next) && files.list(&holder).is_ok()
        }),
        ("creation fails", {
            let files = FakeFiles::new().with_failing_call(FilesOp::MakeTempDir, 1, FileError::Other("denied".into()));
            make_folder(&files, &FakeRepo::new()).is_err_and(|e| e.to_string().contains("denied"))
                && files.list(&temp).is_ok_and(|entries| entries.is_empty())
        }),
        ("case folder fails", {
            let files = FakeFiles::new().with_failing_call(FilesOp::MakeDir, 1, FileError::Other("denied".into()));
            make_folder(&files, &FakeRepo::new()).is_err_and(|e| e.to_string().contains("denied"))
                && files.list(&temp).is_ok_and(|entries| entries.is_empty())
        }),
        ("init fails", {
            let files = FakeFiles::new();
            let repo = FakeRepo::new().with_folder(case).with_failure(RepoCall::Init, RepoError::Unavailable);
            make_folder(&files, &repo).is_err_and(|e| e.to_string().starts_with("git init"))
                && files.list(&temp).is_ok_and(|entries| entries.is_empty())
        }),
    ];
    let failed: Vec<_> = rows.into_iter().filter_map(|(name, passed)| (!passed).then_some(name)).collect();
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
