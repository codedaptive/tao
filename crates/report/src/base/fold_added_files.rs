use ports::{ChangeKind, ChangedPath};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

pub fn fold_added_files(lines: &mut BTreeMap<PathBuf, Vec<Range<u32>>>, changes: Vec<ChangedPath>) {
    for change in changes {
        if change.kind == ChangeKind::Added {
            lines.entry(PathBuf::from(change.path)).or_insert_with(|| vec![1..u32::MAX]);
        }
    }
}
