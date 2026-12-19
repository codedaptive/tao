// codechi:test zut
use super::nested_pin::nested_pin;

#[test]
fn maps_nested_pin() {
    for (input, expected) in [
        (
            ccvcslib::NestedPin { path: "sub".into(), revision: ccvcslib::Revision("abc".into()) },
            ports::NestedPin { path: "sub".into(), revision: ports::Oid("abc".into()) },
        ),
        (
            ccvcslib::NestedPin { path: "a/b".into(), revision: ccvcslib::Revision("def".into()) },
            ports::NestedPin { path: "a/b".into(), revision: ports::Oid("def".into()) },
        ),
    ] {
        assert_eq!(nested_pin(input), expected);
    }
}
