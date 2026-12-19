// codechi:test zut
use crate::names_to_try::names_to_try;
use crate::pathext::pathext;
use ports::PathEnv;
use std::ffi::OsStr;

#[test]
fn platform_extensions() {
    for (value, windows) in [
        (None, vec!["x.COM", "x.EXE", "x.BAT", "x.CMD"]),
        (Some(".CMD;.BAT"), vec!["x.CMD", "x.BAT"]),
    ] {
        let env = PathEnv { path: None, pathext: value.map(Into::into) };
        let expected = if cfg!(windows) { windows } else { vec!["x"] };
        assert_eq!(names_to_try(OsStr::new("x"), pathext(&env)), expected, "{value:?}");
    }
}
