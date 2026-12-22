// codechi:test zut
use super::EnvVars;
use std::ffi::OsStr;

#[test]
fn get_finds_the_first_value_by_name() {
    let vars = EnvVars(vec![("CARGO_HOME".into(), "/c".into()), ("HOME".into(), "/h".into()), ("HOME".into(), "/x".into())]);
    let rows: [(&str, Option<&str>); 4] =
        [("CARGO_HOME", Some("/c")), ("HOME", Some("/h")), ("PATH", None), ("", None)];
    for (name, want) in rows {
        assert_eq!(vars.get(name), want.map(OsStr::new), "{name}");
    }
    let other_case = if cfg!(windows) { Some(OsStr::new("/c")) } else { None };
    assert_eq!(vars.get("cargo_home"), other_case);
    assert_eq!(EnvVars::default().get("HOME"), None);
}
