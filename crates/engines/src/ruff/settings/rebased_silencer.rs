use super::{Silencer, SilencerSource};
use crate::ruff::path_from;
use std::path::Path;

pub(crate) fn rebased_silencer(silencer: &Silencer, folder: &Path, cwd: &Path) -> Silencer {
    let mut rebased = silencer.clone();
    let Some(glob) = silencer.glob.as_deref() else { return rebased };
    if silencer.source != SilencerSource::Tao || !glob.contains('/') || glob.starts_with('/') {
        return rebased;
    }
    let relative = path_from(cwd, folder);
    let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
    if !parts.is_empty() {
        rebased.glob = Some(format!("{}/{glob}", parts.join("/")));
    }
    rebased
}
