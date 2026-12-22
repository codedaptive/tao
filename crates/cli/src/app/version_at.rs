use super::canonical_folder::canonical_folder;
use rules::Engine;
use std::path::Path;

pub(crate) fn version_at(
    engine: Engine,
    folder: &Path,
    ports: engines::EnginePorts<'_>,
) -> Option<String> {
    canonical_folder(folder).ok().and_then(|c| engines::version_in(engine, &c, ports))
}
