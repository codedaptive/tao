// codechi:test zit
use super::folder_link::folder_link;
use crate::home_files::read_under_home;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

struct Home(PathBuf);
impl Home {
    fn new() -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        let path = std::env::temp_dir().join(format!("cctao-read-home-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
        fs::create_dir(&path).unwrap();
        Self(path)
    }
}
impl Drop for Home {
    fn drop(&mut self) { fs::remove_dir_all(&self.0).unwrap(); }
}

#[test]
fn read_regular_and_missing_without_creating() {
    let home = Home::new();
    fs::create_dir(home.0.join("state")).unwrap();
    fs::write(home.0.join("state/keys"), "one\ntwo\n").unwrap();
    fs::write(home.0.join("state/binary"), b"\xff").unwrap();
    fs::create_dir(home.0.join("state/folder")).unwrap();
    for (name, base, folders, file, expected) in [
        ("file", Some(home.0.as_path()), &["state"][..], "keys", Some("one\ntwo\n")),
        ("file at folder", Some(home.0.as_path()), &["state", "keys"][..], "child", None),
        ("not UTF-8", Some(home.0.as_path()), &["state"][..], "binary", None),
        ("folder at file", Some(home.0.as_path()), &["state"][..], "folder", None),
        ("missing file", Some(home.0.as_path()), &["state"][..], "missing", None),
        ("missing folder", Some(home.0.as_path()), &["missing"][..], "keys", None),
        ("no home", None, &["state"][..], "keys", None),
        ("empty home", Some(Path::new("")), &["state"][..], "keys", None),
    ] {
        assert_eq!(read_under_home(base, folders, file).as_deref(), expected, "{name}");
    }
    assert!(!home.0.join("missing").exists());
    assert!(!home.0.join("state/missing").exists());
}

#[test]
fn read_refuses_folder_link() {
    let home = Home::new();
    fs::create_dir(home.0.join("real")).unwrap();
    fs::write(home.0.join("real/keys"), "secret").unwrap();
    folder_link(&home.0.join("real"), &home.0.join("linked"));
    assert_eq!(read_under_home(Some(&home.0), &["linked"], "keys"), None);
}

// A file symlink on Windows needs admin rights or developer mode, and a junction links folders only.
#[cfg(unix)]
#[test]
fn read_refuses_file_link() {
    use std::os::unix::fs::symlink;
    let home = Home::new();
    fs::create_dir(home.0.join("real")).unwrap();
    fs::write(home.0.join("real/keys"), "secret").unwrap();
    symlink(home.0.join("real/keys"), home.0.join("real/link")).unwrap();
    assert_eq!(read_under_home(Some(&home.0), &["real"], "link"), None);
}
