use crate::types::Stop;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub(super) fn asked_once(
    memo: &Mutex<HashMap<PathBuf, Result<Vec<PathBuf>, Stop>>>,
    top: &Path,
    ask: impl FnOnce() -> Result<Vec<PathBuf>, Stop>,
) -> Result<Vec<PathBuf>, Stop> {
    let known = memo.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(top).cloned();
    if let Some(known) = known {
        return known;
    }
    let answer = ask();
    memo.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(top.to_path_buf(), answer.clone());
    answer
}
