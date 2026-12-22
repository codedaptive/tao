// codechi:test zut
//! Unit tests for base_copy_name.rs: the name carries the process id and the copy's number.

use crate::base_copy_name::base_copy_name;

#[test]
fn the_name_is_cctao_base_pid_n() {
    let cases = [(42, 0, "cctao-base-42-0"), (7, 13, "cctao-base-7-13")];
    for (pid, n, want) in cases {
        assert_eq!(base_copy_name(pid, n), want, "{pid} {n}");
    }
}
