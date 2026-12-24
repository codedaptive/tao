use crate::EnginePorts;
use crate::narrow_keep::narrow_keep;
use crate::source_files::source_files;
use crate::types::Stop;
use rules::Engine;
use std::path::{Path, PathBuf};

pub(crate) fn swift_files(folder: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    source_files(folder, narrow_keep(Engine::SwiftLint), ports)
}
