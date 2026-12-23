use ports::{Repo, RepoError};
use std::path::{Path, PathBuf};

pub(crate) fn git_toplevel(repo: &dyn Repo, dir: &Path) -> Result<PathBuf, RepoError> {
    repo.top(dir).map(|top| top.components().collect())
}
