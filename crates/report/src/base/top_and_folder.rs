//! `top_and_folder`: the repository top, and the rule file's folder relative to it.
//! No sibling unit test: it is git and file-system wiring, covered by the ZITs `tests/compare.rs` and
//! `tests/new_only.rs`.

use super::folder_from_top;
use crate::ReportError;
use ccvcslib::{GitVcs, Vcs};
use rules::RuleFile;
use std::path::{Path, PathBuf};

/// The top of the repository holding `repo`, as ccvcslib's `working_copy_root` gave it (so the caller asks ccvcslib
/// there and a subfolder `repo` still covers the whole working copy), and the rule file's folder relative to that top.
/// Finding paths are relative to the rule file's folder, so the folder (a relative one against the current directory)
/// and the top are both canonicalized, giving one path form to compare (git prints `C:/...` on Windows where
/// canonicalize gives `\\?\C:\...`), and the folder is taken relative to the top. A failed ccvcslib question is
/// `ReportError::Vcs`; a folder or top that cannot be canonicalized, or a folder outside the repository, is
/// `ReportError::Folder`.
pub(crate) fn top_and_folder(rules: &RuleFile, repo: &Path) -> Result<(PathBuf, PathBuf), ReportError> {
    let top = GitVcs::default().working_copy_root(repo).map_err(ReportError::Vcs)?;
    let folder_abs = std::fs::canonicalize(&rules.folder)
        .map_err(|err| ReportError::Folder { folder: rules.folder.clone(), why: err.to_string() })?;
    let top_abs = std::fs::canonicalize(&top).map_err(|err| ReportError::Folder {
        folder: rules.folder.clone(),
        why: format!("cannot resolve the repository top {}: {err}", top.display()),
    })?;
    let folder = folder_from_top(&top_abs, &folder_abs).ok_or_else(|| ReportError::Folder {
        folder: rules.folder.clone(),
        why: format!("not inside the repository at {}", top.display()),
    })?;
    Ok((top, folder))
}
