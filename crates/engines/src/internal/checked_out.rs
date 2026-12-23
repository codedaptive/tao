use ports::{TrackedEntry, WorkTreeState};
use std::path::PathBuf;

pub(crate) fn checked_out(entries: Vec<TrackedEntry>) -> Vec<PathBuf> {
    entries.into_iter().filter(|entry| entry.state == WorkTreeState::CheckedOut).map(|entry| entry.path).collect()
}
