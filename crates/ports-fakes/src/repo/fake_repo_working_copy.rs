use ports::{AddedLines, Changes, ChangesSince, NestedPin, Oid, TrackedEntry};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub(super) struct WorkingCopy {
    pub head: Oid,
    pub tracked: Vec<TrackedEntry>,
    pub untracked: Vec<PathBuf>,
    pub ignored: Vec<String>,
    pub pins: Vec<NestedPin>,
    pub changes: Vec<(ChangesSince, Changes)>,
    pub lines: BTreeMap<Oid, Vec<AddedLines>>,
}
