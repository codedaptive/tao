// codechi:test zit
use super::real_ports::{real_clock, real_ports};
use crate::app::CheckWorld;

#[test]
fn conditions_absent_variable() {
    assert_eq!((CheckWorld::real(real_ports(), None, real_clock()).env)(""), None);
}
