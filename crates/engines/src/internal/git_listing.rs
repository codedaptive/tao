use crate::checked_out::checked_out;
use crate::git_stop::git_stop;
use crate::types::Stop;
use crate::EnginePorts;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

pub(crate) fn git_listing(top: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    let mut listed = asked_once(&ports.memo.listed, top, || {
        ports.repo.tracked_entries(top).map(checked_out).map_err(|err| git_stop(err, ports))
    })?;
    listed.extend(untracked_listed(top, ports)?);
    Ok(listed)
}

pub(crate) fn untracked_listed(top: &Path, ports: EnginePorts<'_>) -> Result<Vec<PathBuf>, Stop> {
    asked_once(&ports.memo.untracked, top, || {
        ports.repo.untracked_entries(top).map_err(|err| git_stop(err, ports))
    })
}

fn asked_once(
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
