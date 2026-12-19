// codechi:test zut
use super::oid::oid;
use ccvcslib::Revision;
use ports::Oid;

#[test]
fn maps_oid() {
    for (input, expected) in [("", ""), ("not an id", "not an id"), ("aBcD", "aBcD")] {
        assert_eq!(oid(Revision(input.into())), Oid(expected.into()));
    }
}
