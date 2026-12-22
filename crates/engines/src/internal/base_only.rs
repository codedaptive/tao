use crate::EnginePorts;

use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::widened_only::widened_only;
use ports::{ChangesSince, Oid};
use rules::RelPath;
use std::path::Path;

pub(crate) fn base_only(folder: &Path, revision: &Oid, only: &[RelPath], ports: EnginePorts<'_>) -> Result<Vec<RelPath>, Stop> {
    if only.is_empty() {
        return Ok(Vec::new());
    }
    let changes = ports.repo
        .changes(folder, &ChangesSince::Revision(revision.clone()))
        .map_err(|err| git_stop(err, ports))?;
    Ok(widened_only(only, &changes.map(|changes| changes.paths).unwrap_or_default()))
}
