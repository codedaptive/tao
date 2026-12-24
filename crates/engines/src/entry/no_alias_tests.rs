// codechi:test zut
use super::no_alias;

#[test]
fn no_alias_returns_none() {
    assert_eq!(no_alias("E711"), None);
}
