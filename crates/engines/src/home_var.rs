//! `HOME_VAR`: the variable that names the user's home folder on this platform.

/// `HOME` on macOS and Linux; `USERPROFILE` on Windows, where `HOME` is not read (SPEC-platforms, "The home folder").
pub const HOME_VAR: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
