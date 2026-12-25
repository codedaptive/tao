use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn remove_base_copy(copy: &Path, links: &[PathBuf], files: &dyn Files) -> Result<(), String> {
    for link in links {
        let _ = files.remove_entry(link);
    }
    files.remove_temp_dir(copy)
        .map_err(|err| format!("cctao: cannot remove the base copy {}: {err}", copy.display()))
}
