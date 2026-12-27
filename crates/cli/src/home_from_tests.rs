// codechi:test zut
use std::ffi::OsString;
use std::path::PathBuf;

use super::home_from::home_from;
use crate::Home;

#[test]
fn the_home_folder_from_the_value_given() {
    let absolute = PathBuf::from(crate::native_absolute::native_absolute("Users/ann"));
    let rows = [
        ("set", Some(absolute.clone().into_os_string()), Home::Absolute(absolute)),
        ("unset", None, Home::Unset),
        ("empty", Some(OsString::new()), Home::Unset),
        ("relative", Some(OsString::from("home/ann")), Home::NotAbsolute(PathBuf::from("home/ann"))),
        #[cfg(windows)]
        ("rooted without drive", Some(OsString::from(r"\Users\ann")), Home::NotAbsolute(PathBuf::from(r"\Users\ann"))),
        #[cfg(windows)]
        ("drive relative", Some(OsString::from("C:Users")), Home::NotAbsolute(PathBuf::from("C:Users"))),
    ];
    for (case, value, expected) in rows {
        assert_eq!(home_from(value), expected, "{case}");
    }
}
