// codechi:test zut
use super::changed_path::changed_path;

#[test]
fn maps_changed_path() {
    for (input, expected) in [
        (
            ccvcslib::ChangedPath { path: "a".into(), kind: ccvcslib::ChangeKind::Deleted },
            ports::ChangedPath { path: "a".into(), kind: ports::ChangeKind::Deleted },
        ),
        (
            ccvcslib::ChangedPath { path: "b".into(), kind: ccvcslib::ChangeKind::Renamed { from: "x".into() } },
            ports::ChangedPath { path: "b".into(), kind: ports::ChangeKind::Renamed { from: "x".into() } },
        ),
    ] {
        assert_eq!(changed_path(input), expected);
    }
}
