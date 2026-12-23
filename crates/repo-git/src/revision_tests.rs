// codechi:test zut
use super::revision::revision;
use ccvcslib::Revision;
use ports::Oid;

#[test]
fn maps_revision() {
    for (input, expected) in [("", ""), ("not an id", "not an id"), ("aBcD", "aBcD")] {
        assert_eq!(revision(&Oid(input.into())), Revision(expected.into()));
    }
}
