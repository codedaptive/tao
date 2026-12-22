// codechi:test zit
use crate::Disk;
use ports::{FileError, Files};
use std::fs::{self, File};
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn removed_after_open() {
    let fixture = Fixture(Disk.make_temp_dir("single-link").unwrap());
    let path = fixture.0.join("file");
    fs::write(&path, b"hello\n").unwrap();
    let file = File::open(&path).unwrap();
    fs::remove_file(&path).unwrap();
    assert_eq!(crate::single_link_bytes::single_link_bytes(file), Err(FileError::Changed));
}
