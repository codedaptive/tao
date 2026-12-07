//! Ensures folders under a test-owned home, refusing files and links.

use super::super::ensure_folder;
#[cfg(unix)]
use super::folder_link::folder_link;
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
        let result = ensure_folder(&path);
        if is_file {
            assert_eq!(result.unwrap_err().to_string(), format!("{} is not where cctao writes under HOME", path.display()), "{name}");
            assert_eq!(fs::read(&path).unwrap(), b"unchanged", "{name}");
        } else {
            assert!(result.is_ok(), "{name}: {result:?}");
            assert!(path.is_dir(), "{name}");
        }
    }
}

// Windows makes a symbolic link only in Developer Mode or with admin rights.
#[cfg(unix)]
#[test]
fn ensure_folder_refuses_a_link_without_writing_through_it() {
    let home = Home::new();
    let target = Home::new();
    let path = home.0.join("linked");
    folder_link(&target.0, &path);

    assert!(ensure_folder(&path).is_err());
    assert!(fs::symlink_metadata(&path).unwrap().file_type().is_symlink());
    assert_eq!(fs::read_dir(&target.0).unwrap().count(), 0);
}
