// codechi:test zit
use super::super::append_log;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-append-log-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Home {
    fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
}

#[test]
fn append_log_boundaries_and_blocked_rotation() {
    for (name, existing, line, bound, blocked, expected, older) in [
        ("empty_over_bound", "", "long", 2, false, "long\n", None),
        ("exact_fit", "ab", "cd", 5, false, "abcd\n", None),
        ("newline_over_bound", "ab", "cd", 4, false, "cd\n", Some("ab")),
        ("rotation_target_directory", "ab", "cd", 4, true, "ab", None),
    ] {
        let home = Home::new();
        let folder = home.0.join("logs");
        std::fs::create_dir(&folder).unwrap();
        let log = folder.join("log");
        let rotated = folder.join("log.1");
        std::fs::write(&log, existing).unwrap();
        if blocked { std::fs::create_dir(&rotated).unwrap(); }
        append_log(&host::Disk, Some(&home.0), &["logs"], "log", line, bound, &crate::refusal_overrides::RefusalOverrides::default());
        assert_eq!(std::fs::read_to_string(&log).unwrap(), expected, "{name}");
        if blocked {
            assert!(rotated.is_dir(), "{name}");
        } else if let Some(text) = older {
            assert_eq!(std::fs::read_to_string(&rotated).unwrap(), text, "{name}");
        } else {
            assert!(!rotated.exists(), "{name}");
        }
    }
}

#[test]
fn append_log_keeps_a_full_log_when_the_rename_fails() {
    let home = Home::new();
    let folder = home.0.join("logs");
    std::fs::create_dir(&folder).unwrap();
    let log = folder.join("log");
    std::fs::write(&log, b"ab").unwrap();
    let fake = ports_fakes::FakeFiles::new()
        .with_file(&log, "ab")
        .with_failing_call(ports_fakes::FilesOp::Rename, 1, ports::FileError::Other("rename refused".into()));

    append_log(&fake, Some(&home.0), &["logs"], "log", "cd", 4, &crate::refusal_overrides::RefusalOverrides::default());

    assert_eq!(ports::Files::read_bytes(&fake, &log).unwrap(), b"ab");
    assert!(matches!(ports::Files::read_link_info(&fake, &folder.join("log.1")), Err(ports::FileError::NotFound)));
}
