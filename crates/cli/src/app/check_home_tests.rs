// codechi:test zut
use super::check_home::check_home;
use crate::Home;
use std::path::PathBuf;

#[test]
fn check_home_classifies_and_reports_home() {
    let absolute = PathBuf::from(crate::native_absolute::native_absolute("Users/ann"));
    let rows = [
        ("unset", Home::Unset, None, String::new()),
        ("absolute", Home::Absolute(absolute.clone()), Some(absolute), String::new()),
        ("relative", Home::NotAbsolute(PathBuf::from("rel/home")), None,
            format!("cctao: {} is not absolute (rel/home), so nothing is kept for this run\n", engines::HOME_VAR)),
        ("control", Home::NotAbsolute(PathBuf::from("rel\u{1b}home")), None,
            format!("cctao: {} is not absolute (rel\\u{{1b}}home), so nothing is kept for this run\n", engines::HOME_VAR)),
    ];
    for (case, home, expected, message) in rows {
        let mut err = Vec::new();
        assert_eq!(check_home(home, &mut err), expected, "{case}");
        assert_eq!(String::from_utf8(err).unwrap(), message, "{case}");
    }
}
