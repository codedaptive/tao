//! `fold_added_files`: files added since the base folded into the added lines.

use ccvcslib::{ChangeKind, ChangedPath};
use std::collections::BTreeMap;
use std::ops::Range;
use std::path::PathBuf;

/// Inserts each path of `changes` whose kind is `ChangeKind::Added` and that is not already a key of `lines` as wholly
/// added (`1..u32::MAX`): every line of a file added since the base is added. git gives an added file that is empty or
/// binary no added lines, so without this its finding with no line would not count as new. A path already a key keeps
/// its ranges, which already cover the file; changed, deleted and renamed paths insert nothing. A caller outside
/// report passes the added-lines map keyed by paths relative to the repository top, and the `paths` of ccvcslib's
/// `Vcs::changes` asked at that top with `ChangesSince::Revision(base)`, after anything it stages, so both answers see
/// the same tree.
pub fn fold_added_files(lines: &mut BTreeMap<PathBuf, Vec<Range<u32>>>, changes: Vec<ChangedPath>) {
    for change in changes {
        if change.kind == ChangeKind::Added {
            lines.entry(PathBuf::from(change.path)).or_insert_with(|| vec![1..u32::MAX]);
        }
    }
}
