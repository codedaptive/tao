use engines::ruff::SettingsVerdict;
use ports::RepoError;
use std::path::{Path, PathBuf};

pub(crate) struct ImportWorld<'a> {
    pub(crate) files: &'a dyn ports::Files,
    pub(crate) toplevel: &'a dyn Fn(&Path) -> Result<PathBuf, RepoError>,
    pub(crate) home: Option<PathBuf>,
    pub(crate) now: &'a dyn Fn() -> u64,
    pub(crate) settings_verdict: &'a dyn Fn(&Path) -> SettingsVerdict,
}
