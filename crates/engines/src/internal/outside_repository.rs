use crate::types::Stop;
use std::path::Path;

pub(crate) fn outside_repository(stop: Stop, folder: &Path, entry_at: &dyn Fn(&Path) -> bool) -> Result<(), Stop> {
    if matches!(stop, Stop::NotOnPath { .. }) || folder.ancestors().any(|dir| entry_at(&dir.join(".git"))) {
        return Err(stop);
    }
    Ok(())
}
