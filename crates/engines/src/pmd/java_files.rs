use super::is_java_source;
use crate::source_files::source_files;
use crate::types::Stop;
use std::path::{Path, PathBuf};

pub(crate) fn java_files(folder: &Path, ports: crate::EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    source_files(folder, is_java_source, ports)
}
