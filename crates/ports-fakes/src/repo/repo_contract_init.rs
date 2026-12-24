use ports::{Oid, Repo, RepoError};
use std::ffi::OsString;
use std::io::ErrorKind;
use std::path::Path;

pub(super) fn check_init(r: &impl Repo, place: &Path, repo: &Path, tip: &Oid) {
    assert_eq!(r.init(repo), Ok(()), "init existing repo");
    assert_eq!(r.top(repo), Ok(repo.to_owned()), "existing top unchanged");
    assert_eq!(r.resolve_revision(repo, "HEAD"), Ok(Some(tip.clone())), "existing HEAD unchanged");

    let missing = place.join("missing");
    assert_eq!(r.init(&missing), Err(RepoError::NotAWorkingCopy), "init missing folder");
    assert_eq!(r.top(&missing), Err(RepoError::NotAWorkingCopy), "missing folder has no top");
    assert!(!missing.exists(), "init did not create missing folder");

    let afile = place.join("afile");
    assert_eq!(r.init(&afile), Err(RepoError::NotAWorkingCopy), "init file");
    assert_eq!(r.top(&afile), Err(RepoError::NotAWorkingCopy), "file has no top");
    assert!(!afile.is_dir(), "init did not turn file into directory");
    assert!(!afile.join(".git").exists(), "init did not create .git under file");

    let plain = place.join("plain");
    assert_eq!(r.top(&plain), Err(RepoError::NotAWorkingCopy), "plain folder before init");
    assert_eq!(
        r.init(&plain),
        Ok(()),
        "init plain folder; plain is_dir: {:?}; place entries: {:?}",
        is_dir(&plain),
        entry_names(place)
    );
    assert_eq!(r.top(&plain), Ok(plain), "plain folder becomes repo top");

    let sub = repo.join("sub");
    assert_eq!(r.top(&sub), Ok(repo.to_owned()), "subfolder starts in parent repo");
    assert_eq!(r.init(&sub), Ok(()), "init nested repo");
    assert_eq!(r.top(&sub), Ok(sub), "subfolder becomes nested repo top");
}

fn is_dir(path: &Path) -> Result<bool, ErrorKind> {
    std::fs::metadata(path).map(|m| m.is_dir()).map_err(|e| e.kind())
}

fn entry_names(dir: &Path) -> Result<Vec<OsString>, ErrorKind> {
    let mut names: Vec<OsString> = std::fs::read_dir(dir)
        .and_then(|entries| entries.map(|e| e.map(|e| e.file_name())).collect())
        .map_err(|e| e.kind())?;
    names.sort();
    Ok(names)
}
