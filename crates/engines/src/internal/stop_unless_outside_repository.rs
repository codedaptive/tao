use crate::types::Stop;
use std::path::Path;

pub(crate) fn stop_unless_outside_repository(stop: Stop, folder: &Path, entry_at: &dyn Fn(&Path) -> bool) -> Result<(), Stop> {
    if folder.ancestors().any(|dir| entry_at(&dir.join(".git"))) {
        return Err(stop);
    }
    Ok(())
}
