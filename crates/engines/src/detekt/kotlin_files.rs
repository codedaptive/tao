use super::is_kotlin_source;
use crate::source_files::source_files;
use crate::types::Stop;
use std::path::{Path, PathBuf};

pub(crate) fn kotlin_files(folder: &Path, ports: crate::EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    source_files(folder, is_kotlin_source, ports)
}
