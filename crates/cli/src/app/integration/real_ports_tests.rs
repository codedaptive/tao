// codechi:test zit
use super::super::real_ports::real_ports;
use std::ptr;

#[test]
fn real_ports_capture_the_process_environment_per_command() {
    let ports = real_ports();
    let next = real_ports();
    assert!(ports.vars == &engines::EnvVars(std::env::vars_os().collect()));
    assert_eq!(ports.env.path, ports.vars.get("PATH").map(Into::into));
    assert!(ptr::addr_eq(ports.repo, next.repo));
    assert!(!ptr::eq(ports.memo, next.memo));
    assert!(!ptr::eq(ports.vars, next.vars));
}
