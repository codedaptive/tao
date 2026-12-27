// codechi:test zut
use super::absolute_home::absolute_home;
use crate::{Home, UsageError};
use std::path::PathBuf;

#[test]
fn absolute_home_classifies_home() {
    let absolute = PathBuf::from(crate::native_absolute::native_absolute("Users/ann"));
    let rows = [
        ("unset", Home::Unset, Ok(None)),
        ("absolute", Home::Absolute(absolute.clone()), Ok(Some(absolute))),
        ("relative", Home::NotAbsolute(PathBuf::from("rel/home")), Err(UsageError {
            what: format!("{} is not absolute (rel/home)", engines::HOME_VAR),
            fix: format!("Set {} to an absolute folder, then run the command again.", engines::HOME_VAR),
        })),
    ];
    for (case, home, expected) in rows {
        assert_eq!(absolute_home(home), expected, "{case}");
    }
}
