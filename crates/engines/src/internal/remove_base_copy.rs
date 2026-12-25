use ports::Files;
use std::path::{Path, PathBuf};

pub(crate) fn remove_base_copy(copy: &Path, links: &[PathBuf], files: &dyn Files) -> Result<(), String> {
    links.iter().map(|link| files.remove_entry(link)).fold(Ok(()), Result::and)
        .and(files.remove_temp_dir(copy))
        .map_err(|err| format!("cctao: cannot remove the base copy {}: {err}", copy.display()))
}
