// codechi:test zut
//! ZUT for home_folder.rs: `home_from`, the home folder from a given value of the platform's variable (set, unset,
//! empty, relative; SPEC-platforms, Tests).

use std::ffi::OsString;
use std::path::PathBuf;

use super::home_folder::home_from;

#[cfg(windows)]
const ABSOLUTE: &str = r"C:\Users\ann";
#[cfg(not(windows))]
const ABSOLUTE: &str = "/home/ann";

#[test]
fn the_home_folder_from_the_value_given() {
    let rows: [(&str, Option<OsString>, Option<PathBuf>); 4] = [
        ("set", Some(OsString::from(ABSOLUTE)), Some(PathBuf::from(ABSOLUTE))),
        ("unset", None, None),
        ("empty", Some(OsString::new()), None),
        ("relative", Some(OsString::from("home/ann")), Some(PathBuf::from("home/ann"))),
    ];
    for (case, value, expected) in rows {
        assert_eq!(home_from(value), expected, "{case}");
    }
}
