// codechi:test zut
use std::ffi::{OsStr, OsString};

use crate::effective_path;

#[test]
fn the_path_the_child_would_see() {
    let rows: &[(&str, &[(&str, &str)], &[&str], Option<&str>, Option<&str>)] = &[
        ("neither: the process value", &[], &[], Some("/usr/bin:/bin"), Some("/usr/bin:/bin")),
        ("env sets it", &[("PATH", "/opt/bin")], &[], Some("/usr/bin"), Some("/opt/bin")),
        ("two env entries: last wins", &[("PATH", "/a"), ("PATH", "/b")], &[], Some("/usr/bin"), Some("/b")),
        ("removed", &[], &["PATH"], Some("/usr/bin"), None),
        ("removed and re-added", &[("PATH", "/opt/bin")], &["PATH"], Some("/usr/bin"), Some("/opt/bin")),
        ("process none, nothing set", &[("HOME", "/h")], &["HOME"], None, None),
        #[cfg(windows)]
        ("Path is PATH on Windows", &[("Path", "/opt/bin")], &[], Some("/usr/bin"), Some("/opt/bin")),
        #[cfg(not(windows))]
        ("Path is not PATH off Windows", &[("Path", "/opt/bin")], &[], Some("/usr/bin"), Some("/usr/bin")),
    ];
    for &(case, env, env_remove, process, expected) in rows {
        let env: Vec<(OsString, OsString)> = env.iter().map(|(name, value)| (name.into(), value.into())).collect();
        let env_remove: Vec<OsString> = env_remove.iter().map(OsString::from).collect();
        let path = effective_path(&env, &env_remove, process.map(OsStr::new));
        assert_eq!(path, expected.map(OsString::from), "{case}");
    }
}
