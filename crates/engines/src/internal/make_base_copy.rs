use crate::EnginePorts;

use crate::base_copy_name::base_copy_name;
use crate::base_copy_guard::BaseCopyGuard;
use crate::failed::failed;
use crate::types::Stop;
use ports::{FileError, Oid};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT: AtomicU64 = AtomicU64::new(0);

pub(crate) fn make_base_copy(top: &Path, revision: &Oid, guard: &mut BaseCopyGuard<'_>, ports: EnginePorts<'_>) -> Result<PathBuf, Stop> {
    let owned = std::env::temp_dir().join(base_copy_name(std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
    let cannot = |why: String| failed(format!("cannot make the base copy {}: {why}", owned.display()));
    if let Err(err) = ports.files.make_dir(&owned) {
        return Err(cannot(match err {
            FileError::Exists => "it already exists".to_owned(),
            _ => err.to_string(),
        }));
    }
    guard.copy = Some(owned.clone());
    let copy = owned.join("base");
    ports.repo.make_working_copy_at(top, revision, &copy).map_err(|err| cannot(err.to_string()))?;
    Ok(copy)
}
