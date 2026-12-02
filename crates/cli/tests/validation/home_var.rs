//! `HOME_VAR`: the variable that names the home folder cctao reads and writes under (SPEC-platforms, The home
//! folder). A test that runs cctao sets it to a folder the test made.

/// `USERPROFILE` on Windows, `HOME` elsewhere.
pub const HOME_VAR: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
