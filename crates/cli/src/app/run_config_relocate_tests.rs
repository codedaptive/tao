// codechi:test zut
use super::run_config_relocate::run_config_relocate;
use crate::Home;

#[test]
fn relocation_reports_the_escaped_home_and_fix_on_stderr() {
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let home = Home::NotAbsolute("rel\u{1b}home".into());
    assert_eq!(run_config_relocate(home, &mut out, &mut err), 2);
    assert!(out.is_empty());
    let err = String::from_utf8(err).unwrap();
    let (reason, fix) = err.split_once("\nnext: ").unwrap();
    let variable = if cfg!(windows) { "USERPROFILE" } else { "HOME" };
    assert!(reason.contains(variable) && reason.contains("rel\\u{1b}home"), "{err:?}");
    assert!(fix.contains(variable), "{err:?}");
}
