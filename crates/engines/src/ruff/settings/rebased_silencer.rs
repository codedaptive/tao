use super::{Silencer, SilencerSource};
use crate::ruff::{across_drives, path_from};
use std::path::Path;

pub(crate) fn rebased_silencer(silencer: &Silencer, folder: &Path, cwd: &Path) -> Result<Silencer, String> {
    let mut rebased = silencer.clone();
    let Some(glob) = silencer.glob.as_deref() else { return Ok(rebased) };
    if silencer.source != SilencerSource::Tao || !glob.contains('/') || glob.starts_with('/') {
        return Ok(rebased);
    }
    if across_drives(cwd, folder) {
        return Err(format!(
            "cannot rewrite per_file_ignores glob \"{glob}\" from {} to {}: they are on different drives or shares",
            folder.display(),
            cwd.display()
        ));
    }
    let relative = path_from(cwd, folder);
    let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
    if !parts.is_empty() {
        rebased.glob = Some(format!("{}/{glob}", parts.join("/")));
    }
    Ok(rebased)
}
