// codechi:test zit
//! Unit tests for advisory_db.rs: CARGO_HOME first, then the home variable's .cargo, an empty value counting as unset; the
//! home variable is the one named (HOME on unix, USERPROFILE on Windows), and the other is not read.

use super::advisory_db;
use crate::types::Stop;
use std::collections::HashMap;
use std::ffi::OsString;
use std::path::PathBuf;

#[test]
fn advisory_db_cases() {
    let missing = |why: &str| Err(Stop::NotAvailable { why: why.into() });
    let unix_none = "no advisory database: neither CARGO_HOME nor HOME is set";
    let windows_none = "no advisory database: neither CARGO_HOME nor USERPROFILE is set";
    let rows: [(&str, &str, &[(&str, &str)], Result<PathBuf, Stop>); 11] = [
        ("CARGO_HOME set", "HOME", &[("CARGO_HOME", "/c"), ("HOME", "/h")], Ok("/c/advisory-db".into())),
        ("only CARGO_HOME", "HOME", &[("CARGO_HOME", "/c")], Ok("/c/advisory-db".into())),
        ("only HOME", "HOME", &[("HOME", "/h")], Ok("/h/.cargo/advisory-db".into())),
        ("CARGO_HOME empty", "HOME", &[("CARGO_HOME", ""), ("HOME", "/h")], Ok("/h/.cargo/advisory-db".into())),
        ("both empty", "HOME", &[("CARGO_HOME", ""), ("HOME", "")], missing(unix_none)),
        ("neither", "HOME", &[], missing(unix_none)),
        ("unix: USERPROFILE not read", "HOME", &[("USERPROFILE", "/u")], missing(unix_none)),
        ("Windows: only USERPROFILE", "USERPROFILE", &[("USERPROFILE", "/u")], Ok("/u/.cargo/advisory-db".into())),
        ("Windows: CARGO_HOME first", "USERPROFILE", &[("CARGO_HOME", "/c"), ("USERPROFILE", "/u")], Ok("/c/advisory-db".into())),
        ("Windows: USERPROFILE empty", "USERPROFILE", &[("USERPROFILE", "")], missing(windows_none)),
        ("Windows: HOME not read", "USERPROFILE", &[("HOME", "/h")], missing(windows_none)),
    ];
    for (label, home_var, vars, expected) in rows {
        let vars: HashMap<&str, &str> = vars.iter().copied().collect();
        let got = advisory_db(home_var, |name| vars.get(name).map(OsString::from));
        assert_eq!(got, expected, "{label}");
    }
}
