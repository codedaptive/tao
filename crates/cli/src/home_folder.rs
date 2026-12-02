//! `home_folder`: the user's home folder from the platform's variable (`HOME_VAR`: HOME; USERPROFILE on Windows).

use std::ffi::OsString;
use std::path::PathBuf;

use crate::home_var::HOME_VAR;

/// The home folder from the environment; `home_from` decides.
pub(crate) fn home_folder() -> Option<PathBuf> {
    home_from(std::env::var_os(HOME_VAR))
}

/// The home folder from the variable's value: None when it is unset or empty, else the path as given. A relative
/// value comes back unchanged; install and uninstall refuse it.
pub(crate) fn home_from(value: Option<OsString>) -> Option<PathBuf> {
    value.filter(|value| !value.is_empty()).map(PathBuf::from)
}
