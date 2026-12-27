// codechi:test zit

use super::super::ensure_folder;
use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-ensure-folder-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn ensure_folder_makes_or_accepts_folders_and_refuses_files() {
    for (name, existing, is_file) in [("missing", false, false), ("folder", true, false), ("file", true, true)] {
        let home = Home::new();
        let path = home.0.join("entry");
        if existing {
            if is_file { fs::write(&path, b"unchanged").unwrap(); }
            else { fs::create_dir(&path).unwrap(); }
        }
        let result = ensure_folder(&path, None);
        if is_file {
            assert_eq!(result.unwrap_err().to_string(), format!("{} is not where cctao writes under HOME", path.display()), "{name}");
            assert_eq!(fs::read(&path).unwrap(), b"unchanged", "{name}");
        } else {
            assert!(result.is_ok(), "{name}: {result:?}");
            assert!(path.is_dir(), "{name}");
        }
    }
}

#[test]
fn ensure_folder_returns_not_found_when_parent_is_missing() {
    let home = Home::new();
    let parent = home.0.join("missing");
    let child = parent.join("child");
    assert_eq!(ensure_folder(&child, None).unwrap_err().kind(), std::io::ErrorKind::NotFound);
    assert!(!parent.exists());
}

#[cfg(unix)]
#[test]
fn ensure_folder_returns_metadata_error_for_a_file_parent() {
    let home = Home::new();
    let parent = home.0.join("file");
    fs::write(&parent, b"unchanged").unwrap();
    let child = parent.join("child");
    assert_eq!(ensure_folder(&child, None).unwrap_err().kind(), std::io::ErrorKind::NotADirectory);
    assert_eq!(fs::read(&parent).unwrap(), b"unchanged");
    assert!(!child.exists());
}
