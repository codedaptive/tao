use super::folder_from_top;
use crate::ReportError;
use ports::{Files, Repo};
use rules::RuleFile;
use std::path::{Path, PathBuf};

pub(crate) fn top_and_folder(
    rules: &RuleFile,
    dir: &Path,
    repo: &dyn Repo,
    files: &dyn Files,
) -> Result<(PathBuf, PathBuf), ReportError> {
    let top = repo.top(dir).map_err(ReportError::Vcs)?;
    let folder_abs = files.resolve_dir(&rules.folder)
        .map_err(|err| ReportError::Folder { folder: rules.folder.clone(), why: err.to_string() })?;
    let top_abs = files.resolve_dir(&top).map_err(|err| ReportError::Folder {
        folder: rules.folder.clone(),
        why: format!("cannot resolve the repository top {}: {err}", top.display()),
    })?;
    let folder = folder_from_top(&top_abs, &folder_abs).ok_or_else(|| ReportError::Folder {
        folder: rules.folder.clone(),
        why: format!("not inside the repository at {}", top.display()),
    })?;
    Ok((top, folder))
}
