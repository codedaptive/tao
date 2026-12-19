use super::ranges_by_path;
use crate::ReportError;
use ccvcslib::{ChangedPath, ChangesSince, Revision, Vcs};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::{Path, PathBuf};

pub(crate) fn added_since(
    vcs: &impl Vcs,
    top: &Path,
    revision: &Revision,
) -> Result<(BTreeMap<PathBuf, Vec<Range<u32>>>, Vec<ChangedPath>), ReportError> {
    let added = vcs.added_lines(top, revision, &[]).map_err(ReportError::Vcs)?;
    let changes = vcs
        .changes(top, &ChangesSince::Revision(revision.clone()))
        .map_err(ReportError::Vcs)?
        .map_or_else(Vec::new, |changes| changes.paths);
    Ok((ranges_by_path(added), changes))
}
