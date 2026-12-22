use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn remove_base_copy(copy: &Path, links: &[PathBuf], files: &dyn Files) {
    let removed = links.iter().try_for_each(|link| files.remove_entry(link)).and_then(|()| files.remove_temp_dir(copy));
    if let Err(err) = removed {
        eprintln!("cctao: cannot remove the base copy {}: {err}", copy.display());
    }
}
