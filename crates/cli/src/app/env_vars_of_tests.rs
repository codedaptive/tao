// codechi:test zut
use super::env_vars_of::env_vars_of;
use engines::EnvVars;
use std::ffi::OsString;

#[test]
fn env_vars_of_keeps_only_the_listed_names() {
    let rows: &[(&str, &[(&str, &str)], &[(&str, &str)])] = &[
        ("cargo home", &[("CARGO_HOME", "cargo")], &[("CARGO_HOME", "cargo")]),
        ("home", &[("HOME", "home")], &[("HOME", "home")]),
        ("user profile", &[("USERPROFILE", "profile")], &[("USERPROFILE", "profile")]),
        ("hadolint prefix", &[("HADOLINT_IGNORE", "DL3000")], &[("HADOLINT_IGNORE", "DL3000")]),
        ("path", &[("PATH", "/bin")], &[("PATH", "/bin")]),
        ("pathext", &[("PATHEXT", ".EXE")], &[("PATHEXT", ".EXE")]),
        ("cctao session", &[("CCTAO_SESSION", "s1")], &[("CCTAO_SESSION", "s1")]),
        ("codeteam session", &[("CODETEAM_SESSION", "s2")], &[("CODETEAM_SESSION", "s2")]),
        ("tokens saved", &[("CCTAO_TOKENS_SAVED", "17")], &[("CCTAO_TOKENS_SAVED", "17")]),
        ("worker jobs", &[("CCTAO_JOBS", "4")], &[("CCTAO_JOBS", "4")]),
        ("unlisted", &[("SECRET_TOKEN", "secret")], &[]),
        ("prefix without underscore", &[("HADOLINT", "x")], &[]),
        ("prefix not at start", &[("XHADOLINT_X", "x")], &[]),
        ("name is not prefix", &[("PATHX", "x")], &[]),
        #[cfg(windows)]
        ("mixed case path windows", &[("Path", "p")], &[("Path", "p")]),
        #[cfg(not(windows))]
        ("mixed case path other", &[("Path", "p")], &[]),
        #[cfg(windows)]
        ("mixed case prefix windows", &[("hadolint_x", "h")], &[("hadolint_x", "h")]),
        #[cfg(not(windows))]
        ("mixed case prefix other", &[("hadolint_x", "h")], &[]),
        (
            "order and unchanged values",
            &[("PATH", "  /bin:é  "), ("SECRET_TOKEN", "discard"), ("HOME", ""), ("PATH", "second")],
            &[("PATH", "  /bin:é  "), ("HOME", ""), ("PATH", "second")],
        ),
    ];
    for &(label, input, expected) in rows {
        let input: Vec<(OsString, OsString)> = input.iter().map(|&(name, value)| (name.into(), value.into())).collect();
        let expected = EnvVars(expected.iter().map(|&(name, value)| (name.into(), value.into())).collect());
        assert_eq!(env_vars_of(input), expected, "{label}");
    }
    for &name in engines::READ_NAMES {
        let input = vec![(OsString::from(name), OsString::from("value"))];
        assert_eq!(env_vars_of(input), EnvVars(vec![(name.into(), "value".into())]), "READ_NAMES: {name}");
    }
}
