use super::revision_entry_kind::revision_entry_kind;
use super::work_tree_state::work_tree_state;
use ports::TrackedEntry;

pub(super) fn tracked_entry(value: ccvcslib::TrackedEntry) -> Result<TrackedEntry, ports::RepoError> {
    Ok(TrackedEntry {
        path: value.path,
        kind: revision_entry_kind(value.kind)?,
        state: work_tree_state(value.state),
    })
}
