// codechi:test zit
use super::super::session_keys;
use std::collections::HashSet;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-session-keys-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Home {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn session_keys_cases() {
    for (name, session, contents, expected) in [
        ("invalid_name", "..", "hidden\n", Vec::<&str>::new()),
        ("blank_and_duplicate", "test", "a\n\nb\na\n\n", vec!["a", "b"]),
    ] {
        let home = Home::new();
        let folder = home.0.join(".local/state/cctao/sessions");
        std::fs::create_dir_all(&folder).unwrap();
        std::fs::write(folder.join(format!("{session}.keys")), contents).unwrap();
        let expected: HashSet<String> = expected.into_iter().map(str::to_string).collect();
        assert_eq!(session_keys(Some(&home.0), session), expected, "{name}");
    }
}

#[cfg(unix)]
#[test]
fn session_keys_refuses_file_symlink() {
    let home = Home::new();
    let folder = home.0.join(".local/state/cctao/sessions");
    std::fs::create_dir_all(&folder).unwrap();
    let target = home.0.join("target");
    std::fs::write(&target, "key\n").unwrap();
    std::os::unix::fs::symlink(&target, folder.join("test.keys")).unwrap();
    assert_eq!(session_keys(Some(&home.0), "test"), HashSet::new(), "store_symlink");
}
