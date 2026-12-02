//! `HOME_VAR`: the environment variable that names the user's home folder on this platform (SPEC-platforms, The home
//! folder).

/// `USERPROFILE` on Windows; `HOME` is not read there.
#[cfg(windows)]
pub(crate) const HOME_VAR: &str = "USERPROFILE";

/// `HOME` on macOS, Linux and every other unix.
#[cfg(not(windows))]
pub(crate) const HOME_VAR: &str = "HOME";
