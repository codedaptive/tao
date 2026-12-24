// codechi:test zut
use crate::Oid;

const SHA1: &str = "0123456789abcdef0123456789abcdef01234567";

#[test]
fn uppercase_is_accepted_and_stored_lowercase() {
    let oid = Oid::parse("0123456789ABCDEF0123456789ABCDEF01234567");
    assert_eq!(oid.map(|o| o.0), Some("0123456789abcdef0123456789abcdef01234567".to_string()));
}

#[test]
fn mixed_case_equals_lowercase() {
    assert_eq!(Oid::parse("0123456789AbCdEf0123456789aBcDeF01234567").map(|o| o.0), Some(SHA1.to_string()));
}

#[test]
fn a_string_that_is_not_a_full_revision_id_is_refused() {
    assert_eq!(Oid::parse("0123456789abcdef0123456789abcdef0123456g"), None);
}
