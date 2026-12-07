//! `advisory_db`: the advisory database cctao names to cargo-audit: cargo-audit's own default path.

use crate::types::Stop;
use std::ffi::OsString;
use std::path::PathBuf;

/// cargo-audit's own default database path, from the variables `var` gives by name: `<CARGO_HOME>/advisory-db` when
/// CARGO_HOME is set and non-empty, else `<home>/.cargo/advisory-db` when `home_var` (the platform's home variable,
/// the crate's `HOME_VAR`) is; else `NotAvailable` naming both variables. The variables are only read.
pub(crate) fn advisory_db(home_var: &str, var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, Stop> {
    let set = |name: &str| var(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    set("CARGO_HOME")
        .or_else(|| set(home_var).map(|home| home.join(".cargo")))
        .map(|base| base.join("advisory-db"))
        .ok_or_else(|| Stop::NotAvailable {
            why: format!("no advisory database: neither CARGO_HOME nor {home_var} is set"),
        })
}
