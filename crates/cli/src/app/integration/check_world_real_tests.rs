// codechi:test zit
use super::real_ports::real_ports;
use super::real_report_ports::real_report_ports;
use crate::app::CheckWorld;

#[test]
fn conditions_absent_variable() {
    assert_eq!((CheckWorld::real(real_ports(), None, real_report_ports()).env)(""), None);
}
