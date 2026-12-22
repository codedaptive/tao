use super::canonical_folder::canonical_folder;
use super::real_ports::real_ports;
use rules::Engine;
use std::path::Path;

pub(crate) fn version_at(engine: Engine, folder: &Path) -> Option<String> {
    canonical_folder(folder).ok().and_then(|c| engines::version_in(engine, &c, real_ports()))
}
