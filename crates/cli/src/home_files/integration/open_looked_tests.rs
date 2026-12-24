// codechi:test zit
use crate::home_files::open_looked;
use std::fs;
use std::io::Read;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);

impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!(
            "cctao-open-looked-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}

impl Drop for Home {
    fn drop(&mut self) {
        fs::remove_dir_all(&self.0).unwrap();
    }
}

#[test]
fn open_looked_reads_the_regular_file() {
    let home = Home::new();
    let path = home.0.join("keys");
    fs::write(&path, b"one\ntwo\n").unwrap();
    let looked = fs::symlink_metadata(&path).unwrap();
    let mut bytes = Vec::new();
    open_looked(&path, &looked).unwrap().read_to_end(&mut bytes).unwrap();
    assert_eq!(bytes, b"one\ntwo\n");
}

#[cfg(unix)]
#[test]
fn open_looked_refuses_a_replacement_regular_file() {
    let home = Home::new();
    let path = home.0.join("keys");
    fs::write(&path, b"one").unwrap();
    let looked = fs::symlink_metadata(&path).unwrap();
    fs::hard_link(&path, home.0.join("original")).unwrap();
    let replacement = home.0.join("replacement");
    fs::write(&replacement, b"one").unwrap();
    fs::rename(replacement, &path).unwrap();
    assert!(open_looked(&path, &looked).is_err());
}

#[cfg(windows)]
#[test]
fn open_looked_refuses_a_replacement_junction() {
    let home = Home::new();
    let path = home.0.join("keys");
    fs::write(&path, b"one").unwrap();
    let looked = fs::symlink_metadata(&path).unwrap();
    fs::remove_file(&path).unwrap();
    let target = home.0.join("target");
    fs::create_dir(&target).unwrap();
    super::folder_link::folder_link(&target, &path);
    assert!(open_looked(&path, &looked).is_err());
}
