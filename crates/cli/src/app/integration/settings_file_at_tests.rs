// codechi:test zut
//! Real filesystem cases for settings_file_at, in a test-owned temporary folder.

use super::super::settings_file_at::settings_file_at;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!("cctao-settings-file-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create temporary folder: {error}"),
            }
        }
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn settings_file_at_follows_links_and_distinguishes_errors() {
    let root = TempFolder::new();
    fs::create_dir(root.0.join("folder")).unwrap();
    fs::write(root.0.join("file"), b"settings").unwrap();
    #[cfg(unix)]
    {
        std::os::unix::fs::symlink("file", root.0.join("link")).unwrap();
        std::os::unix::fs::symlink("missing", root.0.join("dangling")).unwrap();
    }
    let mut rows = vec![("missing", Some(false)), ("folder", Some(false)), ("file", Some(true))];
    #[cfg(unix)]
    rows.extend([("link", Some(true)), ("dangling", Some(false)), ("file/child", None)]);
    for (name, expected) in rows {
        let result = settings_file_at(&root.0.join(name));
        match expected {
            Some(value) => assert_eq!(result.unwrap(), value, "{name}"),
            None => assert_ne!(result.unwrap_err().kind(), ErrorKind::NotFound, "{name}"),
        }
    }
}
