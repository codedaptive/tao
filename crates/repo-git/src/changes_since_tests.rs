// codechi:test zut
use super::changes_since::changes_since;
use ccvcslib::{ChangesSince, Revision};
use ports::Oid;

#[test]
fn maps_changes_since() {
    for (input, expected) in [
        (ports::ChangesSince::Revision(Oid("a".into())), ChangesSince::Revision(Revision("a".into()))),
        (ports::ChangesSince::LastRevision, ChangesSince::LastRevision),
    ] {
        assert_eq!(changes_since(&input), expected);
    }
}
