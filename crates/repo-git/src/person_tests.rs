// codechi:test zut
use super::person::person;

#[test]
fn maps_person() {
    for (input, expected) in [
        (
            ccvcslib::Person { name: "A".into(), email: "b@c".into(), date: "12 +0100".into() },
            ports::Person { name: "A".into(), email: "b@c".into(), date: "12 +0100".into() },
        ),
        (
            ccvcslib::Person { name: "D".into(), email: "".into(), date: "30 -0300".into() },
            ports::Person { name: "D".into(), email: "".into(), date: "30 -0300".into() },
        ),
    ] {
        assert_eq!(person(input), expected);
    }
}
