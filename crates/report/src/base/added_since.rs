use super::ranges_by_path;
use crate::ReportError;
use ports::{ChangedPath, ChangesSince, Repo};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

pub(crate) fn added_since(
    repo: &dyn Repo,
    top: &Path,
    base: &ports::Oid,
) -> Result<(BTreeMap<PathBuf, Vec<Range<u32>>>, Vec<ChangedPath>), ReportError> {
    let added = repo.added_lines(top, base, &[]).map_err(ReportError::Vcs)?;
    let changes = repo
        .changes(top, &ChangesSince::Revision(base.clone()))
        .map_err(ReportError::Vcs)?
        .map_or_else(Vec::new, |changes| changes.paths);
    Ok((ranges_by_path(added), changes))
}
