use super::{RevisionEntryKind, WorkTreeState};
use std::path::PathBuf;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TrackedEntry {
    pub path: PathBuf,
    pub kind: RevisionEntryKind,
    pub state: WorkTreeState,
}
