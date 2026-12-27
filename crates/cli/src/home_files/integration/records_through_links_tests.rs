// codechi:test zit
use super::folder_link::folder_link;
use super::read_user_config_tests::Home;
use crate::home_files::{append_savings_log, append_session_keys, append_telemetry_line, StateBound};
use crate::refusal_overrides::RefusalOverrides;
use rules::HomeSetting;
use std::fs;

fn overrides() -> RefusalOverrides {
    let mut overrides = RefusalOverrides::default();
    overrides.set(HomeSetting::RecordsThroughLinks);
    overrides
}

#[test]
fn append_savings_log_folder_links() {
    for (name, link_path, reached) in [
        ("local", ".local", "state/cctao/savings.jsonl"),
        ("state", ".local/state", "cctao/savings.jsonl"),
        ("cctao", ".local/state/cctao", "savings.jsonl"),
    ] {
        let home = Home::new();
        let link = home.0.join(link_path);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        let target = home.0.join("target");
        fs::create_dir(&target).unwrap();
        folder_link(&target, &link);
        append_savings_log(&host::Disk, Some(&home.0), "new", 100, &overrides());
        assert_eq!(fs::read(target.join(reached)).unwrap(), b"new\n", "{name}");
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
    }
}

#[test]
fn append_telemetry_line_folder_links() {
    for (name, link_path, reached) in [
        ("local", ".local", "state/cctao/telemetry/root.jsonl"),
        ("state", ".local/state", "cctao/telemetry/root.jsonl"),
        ("cctao", ".local/state/cctao", "telemetry/root.jsonl"),
        ("telemetry", ".local/state/cctao/telemetry", "root.jsonl"),
    ] {
        let home = Home::new();
        let link = home.0.join(link_path);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        let target = home.0.join("target");
        fs::create_dir(&target).unwrap();
        folder_link(&target, &link);
        append_telemetry_line(&host::Disk, Some(&home.0), "root", "new", 100, &overrides());
        assert_eq!(fs::read(target.join(reached)).unwrap(), b"new\n", "{name}");
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
    }
}

#[test]
fn append_session_keys_folder_links() {
    for (name, link_path, reached) in [
        ("local", ".local", "state/cctao/sessions"),
        ("state", ".local/state", "cctao/sessions"),
        ("cctao", ".local/state/cctao", "sessions"),
        ("sessions", ".local/state/cctao/sessions", ""),
    ] {
        let home = Home::new();
        let link = home.0.join(link_path);
        fs::create_dir_all(link.parent().unwrap()).unwrap();
        let target = home.0.join("target");
        fs::create_dir(&target).unwrap();
        folder_link(&target, &link);
        let sessions = target.join(reached);
        fs::create_dir_all(&sessions).unwrap();
        fs::write(sessions.join("idle.keys"), b"idle\n").unwrap();
        append_session_keys(&host::Disk, Some(&home.0), "test", &["new".into()],
            &StateBound { keys_idle_secs: 1, ..StateBound::DEFAULT }, u64::MAX, &overrides());
        assert_eq!(fs::read(sessions.join("test.keys")).unwrap(), b"new\n", "{name}");
        assert!(!sessions.join("idle.keys").exists(), "{name}");
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
    }
}

#[cfg(unix)]
#[test]
fn append_savings_log_file_links() {
    use std::os::unix::fs::symlink;
    for (name, kind, bound, expected, older) in [
        ("append", "file", 100, Some("old\nnew\n"), None),
        ("rotation", "file", 5, Some("new\n"), Some("old\n")),
        ("blocked_rotation", "blocked", 5, Some("old\n"), None),
        ("dangling", "dangling", 100, None, None),
        ("directory", "directory", 100, None, None),
    ] {
        let home = Home::new();
        let folder = home.0.join(".local/state/cctao");
        fs::create_dir_all(&folder).unwrap();
        let target = home.0.join("actual.log");
        let link = folder.join("savings.jsonl");
        match kind {
            "file" | "blocked" => fs::write(&target, b"old\n").unwrap(),
            "directory" => fs::create_dir(&target).unwrap(),
            _ => {}
        }
        symlink(&target, &link).unwrap();
        if kind == "blocked" {
            fs::write(home.0.join("protected"), b"protected").unwrap();
            symlink(home.0.join("protected"), home.0.join("actual.log.1")).unwrap();
        }
        append_savings_log(&host::Disk, Some(&home.0), "new", bound, &overrides());
        assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
        if let Some(text) = expected { assert_eq!(fs::read_to_string(&target).unwrap(), text, "{name}"); }
        if let Some(text) = older { assert_eq!(fs::read_to_string(home.0.join("actual.log.1")).unwrap(), text, "{name}"); }
        if kind == "dangling" { assert!(!target.exists(), "{name}"); }
        if kind == "directory" { assert_eq!(fs::read_dir(&target).unwrap().count(), 0, "{name}"); }
        if kind == "blocked" {
            assert_eq!(fs::read(home.0.join("protected")).unwrap(), b"protected", "{name}");
            assert!(fs::symlink_metadata(home.0.join("actual.log.1")).unwrap().file_type().is_symlink(), "{name}");
        }
    }
}

#[cfg(any(unix, windows))]
#[test]
fn append_telemetry_line_file_links() {
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    #[cfg(windows)]
    use std::os::windows::fs::symlink_file as symlink;
    let mut failed = Vec::new();
    for (name, bound, expected, older) in [
        ("append", 100, Some("old\nnew\n"), None),
        ("rotation", 5, Some("new\n"), Some("old\n")),
        ("dangling", 100, None, None),
    ] {
        let result = std::panic::catch_unwind(|| {
            let home = Home::new();
            let folder = home.0.join(".local/state/cctao/telemetry");
            fs::create_dir_all(&folder).unwrap();
            let target = home.0.join("actual.log");
            let link = folder.join("root.jsonl");
            if expected.is_some() { fs::write(&target, b"old\n").unwrap(); }
            symlink(&target, &link).unwrap();
            append_telemetry_line(&host::Disk, Some(&home.0), "root", "new", bound, &overrides());
            if let Some(text) = expected { assert_eq!(fs::read_to_string(&target).unwrap(), text, "{name}"); }
            if let Some(text) = older { assert_eq!(fs::read_to_string(home.0.join("actual.log.1")).unwrap(), text, "{name}"); }
            assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
            if name == "dangling" {
                assert!(!target.exists(), "{name}");
                let entries: Vec<_> = fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().path()).collect();
                assert_eq!(entries, [link.clone()], "{name}");
                let entries: Vec<_> = fs::read_dir(&home.0).unwrap().map(|entry| entry.unwrap().path()).collect();
                assert_eq!(entries, [home.0.join(".local")], "{name}");
            }
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}

#[cfg(any(unix, windows))]
#[test]
fn append_session_keys_file_links() {
    #[cfg(unix)]
    use std::os::unix::fs::symlink;
    #[cfg(windows)]
    use std::os::windows::fs::symlink_file as symlink;
    let mut failed = Vec::new();
    for (name, bound, expected) in [
        ("append", 100, Some("old\nnew\n")),
        ("restart", 5, Some("new\n")),
        ("dangling", 100, None),
    ] {
        let result = std::panic::catch_unwind(|| {
            let home = Home::new();
            let folder = home.0.join(".local/state/cctao/sessions");
            fs::create_dir_all(&folder).unwrap();
            let target = home.0.join("actual.keys");
            let link = folder.join("test.keys");
            if expected.is_some() { fs::write(&target, b"old\n").unwrap(); }
            symlink(&target, &link).unwrap();
            append_session_keys(&host::Disk, Some(&home.0), "test", &["new".into()],
                &StateBound { keys_bytes: bound, ..StateBound::DEFAULT }, 0, &overrides());
            if let Some(text) = expected { assert_eq!(fs::read_to_string(&target).unwrap(), text, "{name}"); }
            assert!(fs::symlink_metadata(&link).unwrap().file_type().is_symlink(), "{name}");
            if name == "dangling" {
                assert!(!target.exists(), "{name}");
                let entries: Vec<_> = fs::read_dir(&folder).unwrap().map(|entry| entry.unwrap().path()).collect();
                assert_eq!(entries, [link.clone()], "{name}");
                let entries: Vec<_> = fs::read_dir(&home.0).unwrap().map(|entry| entry.unwrap().path()).collect();
                assert_eq!(entries, [home.0.join(".local")], "{name}");
            }
        });
        if result.is_err() { failed.push(name); }
    }
    assert!(failed.is_empty(), "failed rows: {failed:?}");
}
