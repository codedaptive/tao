use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
pub(crate) struct ProbeMemo {
    pub(crate) tops: Mutex<HashMap<PathBuf, PathBuf>>,
    pub(crate) probed: Mutex<HashSet<(PathBuf, String)>>,
}
