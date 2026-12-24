use crate::types::Stop;
use crate::var_names::CARGO_HOME;
use std::ffi::OsString;
use std::path::PathBuf;

pub(crate) fn advisory_db(home_var: &str, var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, Stop> {
    let set = |name: &str| var(name).filter(|value| !value.is_empty()).map(PathBuf::from);
    set(CARGO_HOME)
        .or_else(|| set(home_var).map(|home| home.join(".cargo")))
        .map(|base| base.join("advisory-db"))
        .ok_or_else(|| Stop::NotAvailable {
            why: format!("no advisory database: neither {CARGO_HOME} nor {home_var} is set"),
        })
}
