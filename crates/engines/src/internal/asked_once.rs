use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub(crate) fn asked_once<T: Clone>(memo: &Mutex<HashMap<PathBuf, T>>, key: &Path, ask: impl FnOnce() -> T) -> T {
    let known = memo.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).get(key).cloned();
    if let Some(known) = known {
        return known;
    }
    let answer = ask();
    memo.lock().unwrap_or_else(|poisoned| poisoned.into_inner()).insert(key.to_path_buf(), answer.clone());
    answer
}
