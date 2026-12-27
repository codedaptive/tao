// codechi:test zit
use super::super::{append_session_keys, StateBound};
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-append-keys-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Home {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn append_session_keys_cases() {
    for (name, session, keys, existing, bound, expected) in [
        ("empty_no_sweep", "test", vec![], None, 20, None),
        ("invalid_name", "..", vec!["a"], None, 20, None),
        ("separate_lines", "test", vec!["a", "b"], None, 20, Some("a\nb\n")),
        ("exact_fit", "test", vec!["b"], Some("a\n"), 4, Some("a\nb\n")),
    ] {
        let home = Home::new();
        let folder = home.0.join(".local/state/cctao/sessions");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join("old.keys"), "old\n").unwrap();
        let path = folder.join(format!("{session}.keys"));
        if let Some(text) = existing { std::fs::write(&path, text).unwrap(); }
        let keys: Vec<String> = keys.into_iter().map(str::to_string).collect();
        append_session_keys(&host::Disk, Some(&home.0), session, &keys, &StateBound { log_bytes: 20, keys_bytes: bound, keys_idle_secs: 1 }, u64::MAX, &crate::refusal_overrides::RefusalOverrides::default());
        if let Some(text) = expected {
            assert_eq!(std::fs::read_to_string(&path).unwrap(), text, "{name}");
        } else {
            assert!(!path.exists(), "{name}");
            assert_eq!(std::fs::read_to_string(folder.join("old.keys")).unwrap(), "old\n", "{name}");
        }
    }
}

#[cfg(unix)]
#[test]
fn append_session_keys_failed_removal_still_appends() {
    use std::os::unix::fs::PermissionsExt;
    let home = Home::new();
    let folder = home.0.join(".local/state/cctao/sessions");
    std::fs::create_dir_all(&folder).unwrap();
    let path = folder.join("test.keys");
    std::fs::write(&path, "a\n").unwrap();
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o555)).unwrap();
    if std::fs::write(folder.join("probe"), "probe").is_ok() {
        std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
        panic!("the folder's mode bits did not refuse a write (root?), so this case cannot run");
    }
    append_session_keys(&host::Disk, Some(&home.0), "test", &["b".to_string()], &StateBound { log_bytes: 20, keys_bytes: 3, keys_idle_secs: 1 }, 0, &crate::refusal_overrides::RefusalOverrides::default());
    std::fs::set_permissions(&folder, std::fs::Permissions::from_mode(0o755)).unwrap();
    assert_eq!(std::fs::read_to_string(path).unwrap(), "a\nb\n", "failed_removal");
}
