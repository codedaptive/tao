//! `HOME_VAR`: the variable that names the home folder cargo-audit's default database is under.

/// `USERPROFILE` on Windows, where `HOME` is not read; `HOME` elsewhere (SPEC-platforms, "The home folder").
pub(crate) const HOME_VAR: &str = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
