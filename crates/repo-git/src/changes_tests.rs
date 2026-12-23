// codechi:test zut
use super::changes::changes;

#[test]
fn maps_changes() {
    for (input, expected) in [
        (
            ccvcslib::Changes { paths: vec![], patch: None },
            ports::Changes { paths: vec![], patch: None },
        ),
        (
            ccvcslib::Changes {
                paths: vec![ccvcslib::ChangedPath { path: "a".into(),
                kind: ccvcslib::ChangeKind::Added }], patch: Some("+x".into()),
            },
            ports::Changes {
                paths: vec![ports::ChangedPath { path: "a".into(),
                kind: ports::ChangeKind::Added }], patch: Some("+x".into()),
            },
        ),
    ] {
        assert_eq!(changes(input), expected);
    }
}
