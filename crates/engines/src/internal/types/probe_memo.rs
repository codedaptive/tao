use super::Stop;
use rules::Engine;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
pub struct ProbeMemo {
    pub(crate) probed: Mutex<HashMap<(Engine, PathBuf), Option<String>>>,
    pub(crate) listed: Mutex<HashMap<PathBuf, Result<Vec<ports::TrackedEntry>, Stop>>>,
    pub(crate) untracked: Mutex<HashMap<PathBuf, Result<Vec<PathBuf>, Stop>>>,
    pub(crate) walked: Mutex<HashMap<PathBuf, Result<Vec<PathBuf>, Stop>>>,
    pub(crate) tops: Mutex<HashMap<PathBuf, Result<PathBuf, Stop>>>,
}
