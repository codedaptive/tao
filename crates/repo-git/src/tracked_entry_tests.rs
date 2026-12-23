// codechi:test zut
use super::tracked_entry::tracked_entry;

#[test]
fn maps_tracked_entry() {
    for (input, expected) in [
        (
            ccvcslib::TrackedEntry {
                path: "f".into(),
                kind: ccvcslib::RevisionEntryKind::Link, state: ccvcslib::WorkTreeState::Missing,
            },
            ports::TrackedEntry {
                path: "f".into(),
                kind: ports::RevisionEntryKind::Link, state: ports::WorkTreeState::Missing,
            },
        ),
        (
            ccvcslib::TrackedEntry {
                path: "b".into(),
                kind: ccvcslib::RevisionEntryKind::File, state: ccvcslib::WorkTreeState::LeftOut,
            },
            ports::TrackedEntry {
                path: "b".into(),
                kind: ports::RevisionEntryKind::File, state: ports::WorkTreeState::LeftOut,
            },
        ),
    ] {
        assert_eq!(tracked_entry(input), Ok(expected));
    }
}
