// codechi:test zut
//! Unit tests for home_var.rs: the platform's home variable.

use super::HOME_VAR;

#[test]
fn home_var_is_the_platforms() {
    #[cfg(windows)]
    assert_eq!(HOME_VAR, "USERPROFILE");
    #[cfg(not(windows))]
    assert_eq!(HOME_VAR, "HOME");
}
