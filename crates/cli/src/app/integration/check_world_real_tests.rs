// codechi:test zit
use crate::app::CheckWorld;

#[test]
fn conditions_absent_variable() {
    assert_eq!((CheckWorld::real().env)(""), None);
}
