// codechi:test zut
use super::EnvVars;
use std::ffi::OsStr;

#[test]
fn iter_gives_every_pair_in_order() {
    let vars = EnvVars(vec![("B".into(), "2".into()), ("A".into(), "1".into())]);
    let got: Vec<(&OsStr, &OsStr)> = vars.iter().collect();
    assert_eq!(got, [(OsStr::new("B"), OsStr::new("2")), (OsStr::new("A"), OsStr::new("1"))]);
    assert_eq!(EnvVars::default().iter().count(), 0);
}
