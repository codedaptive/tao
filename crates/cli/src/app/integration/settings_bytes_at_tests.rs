// codechi:test zit
use super::super::settings_bytes_at::settings_bytes_at;
use std::fs;
use std::io::ErrorKind;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct TempFolder(PathBuf);

impl TempFolder {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        loop {
            let path = std::env::temp_dir().join(format!(
                "cctao-settings-bytes-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&path) {
                Ok(()) => return Self(path),
                Err(error) if error.kind() == ErrorKind::AlreadyExists => continue,
                Err(error) => panic!("create temporary folder: {error}"),
            }
        }
    }
}

impl Drop for TempFolder {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn settings_bytes_at_reads_files_and_distinguishes_errors() {
    let root = TempFolder::new();
    fs::write(root.0.join("file"), b"line-length = 88\n").unwrap();
    fs::create_dir(root.0.join("folder")).unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink(root.0.join("missing"), root.0.join("dangling")).unwrap();
    let rows = [
        ("absent", "missing", Ok(None)),
        ("folder", "folder", Ok(None)),
        #[cfg(unix)]
        ("dangling symbolic link", "dangling", Ok(None)),
        (
            "file bytes",
            "file",
            Ok(Some(b"line-length = 88\n".to_vec())),
        ),
        #[cfg(unix)]
        ("unreadable path", "file/child", Err(())),
    ];
    for (name, path, expected) in rows {
        let result = settings_bytes_at(&host::Disk, &root.0.join(path));
        match expected {
            Ok(value) => assert_eq!(result, Ok(value), "{name}"),
            Err(()) => assert!(result.is_err(), "{name}: got {result:?}"),
        }
    }
}
