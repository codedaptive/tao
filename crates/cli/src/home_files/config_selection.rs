use super::ConfigSource;
use std::path::PathBuf;

#[derive(Debug)]
pub(crate) struct ConfigSelection {
    pub(crate) path: PathBuf,
    pub(crate) source: Result<ConfigSource, String>,
}
