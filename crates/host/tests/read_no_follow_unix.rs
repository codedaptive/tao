// codechi:test zit
#![cfg(unix)]

use host::Disk;
use ports::{FileError, Files};
use std::ffi::OsStr;
use std::fs;
use std::os::unix::ffi::OsStrExt;
use std::path::{Path, PathBuf};

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn the_root_itself_is_not_a_file() {
    assert_eq!(Disk.read_no_follow(Path::new("/"), Path::new("/")), Err(FileError::NotAFile));
}

#[test]
fn an_embedded_nul_is_refused_not_truncated() {
    let fixture = Fixture(Disk.make_temp_dir("host-nul").unwrap());
    let folder = fixture.0.canonicalize().unwrap();
    fs::write(folder.join("a"), b"secret").unwrap();
    let path = folder.join(OsStr::from_bytes(b"a\0b"));
    assert!(matches!(Disk.read_no_follow(&folder, &path), Err(FileError::Other(_))));
}
