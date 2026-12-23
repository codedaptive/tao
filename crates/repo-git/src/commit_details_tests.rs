// codechi:test zut
use super::commit_details::commit_details;

#[test]
fn maps_commit_details() {
    for (parents, expected) in [
        (vec![], vec![]),
        (
            vec![ccvcslib::Revision("x".into()), ccvcslib::Revision("y".into())],
            vec![ports::Oid("x".into()), ports::Oid("y".into())],
        ),
    ] {
        let input = ccvcslib::CommitDetails {
            tree: ccvcslib::Revision("tree".into()),
            parents,
            author: ccvcslib::Person { name: "A".into(), email: "a@b".into(), date: "1 +0000".into() },
            committer: ccvcslib::Person { name: "B".into(), email: "c@d".into(), date: "2 +0000".into() },
            message: "message\n".into(),
        };
        assert_eq!(commit_details(input), ports::CommitDetails {
            tree: ports::Oid("tree".into()),
            parents: expected,
            author: ports::Person { name: "A".into(), email: "a@b".into(), date: "1 +0000".into() },
            committer: ports::Person { name: "B".into(), email: "c@d".into(), date: "2 +0000".into() },
            message: "message\n".into(),
        });
    }
}
