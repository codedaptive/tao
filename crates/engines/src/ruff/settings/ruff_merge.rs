use super::{ProjectSettings, Silencer, StrippedCopy};
use rules::SettingsWin;
use std::path::PathBuf;

pub(crate) struct RuffMerge<'a> {
    pub(crate) settings_win: SettingsWin,
    pub(crate) tao: Vec<Silencer>,
    pub(crate) tao_checks: Vec<String>,
    pub(crate) found: Option<PathBuf>,
    pub(crate) settings: Vec<(PathBuf, Result<ProjectSettings, String>)>,
    pub(crate) texts: Vec<(PathBuf, String)>,
    pub(crate) unreadable: Vec<(PathBuf, String)>,
    pub(crate) stripped: Vec<(PathBuf, Result<StrippedCopy<'a>, String>)>,
}
