use super::Stop;
use rules::{Engine, RelPath};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Mutex;

#[derive(Default)]
pub struct ProbeMemo {
    pub(crate) probed: Mutex<HashMap<(Engine, PathBuf), Option<String>>>,
    pub(crate) listed: Mutex<HashMap<PathBuf, Result<Vec<RelPath>, Stop>>>,
}
