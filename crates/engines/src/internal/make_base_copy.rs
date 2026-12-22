use crate::base_copy_guard::BaseCopyGuard;
use crate::failed::failed;
use crate::types::Stop;
use crate::EnginePorts;
use ports::Oid;
use std::path::{Path, PathBuf};

pub(crate) fn make_base_copy(top: &Path, revision: &Oid, guard: &mut BaseCopyGuard<'_>, ports: EnginePorts<'_>) -> Result<PathBuf, Stop> {
    let owned = ports.files.make_temp_dir("base")
        .map_err(|err| failed(format!("cannot make the base copy: {err}")))?;
    guard.copy = Some(owned.clone());
    let copy = owned.join("base");
    ports.repo.make_working_copy_at(top, revision, &copy)
        .map_err(|err| failed(format!("cannot make the base copy {}: {err}", owned.display())))?;
    Ok(copy)
}
