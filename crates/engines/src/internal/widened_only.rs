use crate::covers::covers;
use ports::{ChangeKind, ChangedPath};
use rules::RelPath;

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
