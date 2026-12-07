//! `widened_only`: a check's `only` paths with the base's names of the files renamed into them.

use crate::covers::covers;
use ccvcslib::{ChangeKind, ChangedPath};
use rules::RelPath;

/// `only` as given, then the old path (`from`) of each rename in `changes` whose new path an `only` entry covers, each
/// once, so the base is checked at the paths its files had there. A `Renamed` copy would add its source too, but
/// ccvcslib's `changes` runs git without copy detection, so a copy comes as `Added` and adds nothing. An empty `only`
/// (the whole tree) gives an empty list: widening it would narrow it.
pub(crate) fn widened_only(only: &[RelPath], changes: &[ChangedPath]) -> Vec<RelPath> {
    if only.is_empty() {
        return Vec::new();
    }
    let mut widened = only.to_vec();
    for change in changes {
        let ChangeKind::Renamed { from } = &change.kind else { continue };
        let from = RelPath::new(from);
        if only.iter().any(|entry| covers(entry, &RelPath::new(&change.path))) && !widened.contains(&from) {
            widened.push(from);
        }
    }
    widened
}
