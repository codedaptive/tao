//! ZUT for home_var.rs: the variable each platform's home folder is read from (SPEC-platforms, The home folder).

use super::home_var::HOME_VAR;

#[cfg(windows)]
#[test]
fn the_home_folder_is_read_from_userprofile() {
    assert_eq!(HOME_VAR, "USERPROFILE");
}

#[cfg(not(windows))]
#[test]
fn the_home_folder_is_read_from_home() {
    assert_eq!(HOME_VAR, "HOME");
}
