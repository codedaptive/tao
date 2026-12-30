// codechi:test zit
use super::home::Home;
use ports_fakes::FakeClock;
use std::{fs, io, path::Path};

pub(super) fn command(home: crate::Home, cwd: &Path, args: &[&str]) -> (u8, String, String) {
    let clock = FakeClock::new(1_795_680_000);
    let process = crate::ProcessValues {
        home,
        vars: engines::EnvVars::default(),
        exe: Err(io::Error::other("no exe")),
        interactive: false,
        clock: &clock,
    };
    let (mut out, mut err) = (Vec::new(), Vec::new());
    let code = crate::run(&args.iter().map(|s| s.to_string()).collect::<Vec<_>>(), cwd, process, &mut out, &mut err);
    (code, String::from_utf8(out).unwrap(), String::from_utf8(err).unwrap())
}

fn put(path: &Path, bytes: &[u8]) {
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, bytes).unwrap();
}

macro_rules! selection_cases {
    ($(($name:ident, $canonical:expr, $legacy:expr, $selected:expr, $recording:literal, $missing:literal)),+ $(,)?) => {$ (
        #[test]
        fn $name() {
            let home = Home::new();
            let cwd = Home::new();
            let canonical = home.0.join(".code-chi/cctao.toml");
            let legacy = home.0.join(".config/cctao/config.toml");
            let canonical_bytes: Option<&[u8]> = $canonical;
            let legacy_bytes: Option<&[u8]> = $legacy;
            if let Some(bytes) = canonical_bytes { put(&canonical, bytes); }
            if let Some(bytes) = legacy_bytes { put(&legacy, bytes); }
            let mut selected = home.0.clone();
            selected.extend($selected);
            for args in [&["state"][..], &["state", "--json"][..]] {
                let (code, out, err) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, args);
                assert_eq!((code, err.as_str()), (0, ""));
                if args.len() == 2 {
                    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
                    assert_eq!(value["config"]["path"], selected.to_str().unwrap());
                    assert_eq!(value["config"]["missing"], $missing);
                    assert_eq!(value["recording"], $recording);
                } else {
                    assert!(out.contains(selected.to_str().unwrap()), "{out}");
                    assert!(out.contains(if $recording { "recording: on" } else { "recording: off" }), "{out}");
                }
                assert_eq!(fs::read(&canonical).ok().as_deref(), canonical_bytes);
                assert_eq!(fs::read(&legacy).ok().as_deref(), legacy_bytes);
                if canonical_bytes.is_none() { assert!(!canonical.parent().unwrap().exists()); }
            }
        }
    )+};
}

selection_cases!(
    (neither_config, None, None, [".code-chi", "cctao.toml"], true, true),
    (canonical_config, Some(b"state = false\n"), None, [".code-chi", "cctao.toml"], false, false),
    (legacy_config, None, Some(b"state = false\n"), [".config", "cctao", "config.toml"], false, false),
    (both_configs, Some(b"state = true\n"), Some(b"state = false\n"), [".code-chi", "cctao.toml"], true, false),
    (empty_canonical_wins, Some(b""), Some(b"state = false\n"), [".code-chi", "cctao.toml"], true, false),
);

#[test]
fn invalid_canonical_does_not_fall_back() {
    let home = Home::new();
    let cwd = Home::new();
    let canonical = home.0.join(".code-chi").join("cctao.toml");
    let legacy = home.0.join(".config/cctao/config.toml");
    put(&canonical, b"state = [invalid\n");
    put(&legacy, b"state = false\n");
    let (code, out, _) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["state", "--json"]);
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["recording"], true);
    assert_eq!(value["config"]["path"], canonical.to_str().unwrap());
    assert!(!value["config"]["ignored"].is_null());
    assert_eq!(fs::read(canonical).unwrap(), b"state = [invalid\n");
    assert_eq!(fs::read(legacy).unwrap(), b"state = false\n");
}

#[cfg(unix)]
#[test]
fn selected_link_is_shown_unresolved_without_changing_either_file() {
    let home = Home::new();
    let cwd = Home::new();
    let outside = Home::new();
    let canonical = home.0.join(".code-chi/cctao.toml");
    let legacy = home.0.join(".config/cctao/config.toml");
    let target = outside.0.join("settings.toml");
    put(&target, b"state = false\n");
    put(&legacy, b"state = true\n");
    fs::create_dir_all(canonical.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(&target, &canonical).unwrap();
    let (code, out, _) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["state", "--json"]);
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["config"]["path"], canonical.to_str().unwrap());
    assert_eq!(value["recording"], false);
    assert_eq!(fs::read_link(canonical).unwrap(), target);
    assert_eq!(fs::read(target).unwrap(), b"state = false\n");
    assert_eq!(fs::read(legacy).unwrap(), b"state = true\n");
}

#[cfg(unix)]
#[test]
fn dangling_canonical_does_not_fall_back() {
    let home = Home::new();
    let cwd = Home::new();
    let canonical = home.0.join(".code-chi/cctao.toml");
    let legacy = home.0.join(".config/cctao/config.toml");
    fs::create_dir_all(canonical.parent().unwrap()).unwrap();
    std::os::unix::fs::symlink(home.0.join("missing"), &canonical).unwrap();
    put(&legacy, b"state = false\n");
    let (code, out, _) = command(crate::Home::Absolute(home.0.clone()), &cwd.0, &["state", "--json"]);
    assert_eq!(code, 0);
    let value: serde_json::Value = serde_json::from_str(&out).unwrap();
    assert_eq!(value["recording"], true);
    assert_eq!(value["config"]["path"], canonical.to_str().unwrap());
    assert!(!value["config"]["ignored"].is_null());
    assert!(fs::symlink_metadata(canonical).unwrap().file_type().is_symlink());
    assert_eq!(fs::read(legacy).unwrap(), b"state = false\n");
}
