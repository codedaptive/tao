// codechi:test zut
use super::import_home::import_home;
use crate::{Home, ImportMode, UsageError};
use std::path::PathBuf;

#[test]
fn import_home_refuses_a_relative_home_except_for_a_dry_run() {
    let absolute = PathBuf::from(crate::native_absolute::native_absolute("Users/ann"));
    let relative_error = UsageError {
        what: format!("{} is not absolute (rel/home)", engines::HOME_VAR),
        fix: format!("Set {} to an absolute folder, then run the command again.", engines::HOME_VAR),
    };
    let rows = [
        ("import relative", ImportMode::Import, Home::NotAbsolute(PathBuf::from("rel/home")), Err(relative_error.clone())),
        ("restore relative", ImportMode::Restore, Home::NotAbsolute(PathBuf::from("rel/home")), Err(relative_error)),
        ("dry run relative", ImportMode::DryRun, Home::NotAbsolute(PathBuf::from("rel/home")), Ok(None)),
        ("import absolute", ImportMode::Import, Home::Absolute(absolute.clone()), Ok(Some(absolute.clone()))),
        ("dry run absolute", ImportMode::DryRun, Home::Absolute(absolute.clone()), Ok(Some(absolute))),
        ("restore unset", ImportMode::Restore, Home::Unset, Ok(None)),
    ];
    for (case, mode, home, expected) in rows {
        assert_eq!(import_home(mode, home), expected, "{case}");
    }
}
