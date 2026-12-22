// codechi:test zut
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
fn single_link_bytes() {
    let mut failures = Vec::new();
    for (name, second_link, remove, expected) in [
        ("one link", false, false, Ok(b"hello\n".to_vec())),
        ("two links", true, false, Err(FileError::HardLinked)),
        ("removed after open", false, true, Err(FileError::Changed)),
    ] {
        let fixture = Fixture(Disk.make_temp_dir("single-link").unwrap());
        let path = fixture.0.join("file");
        fs::write(&path, b"hello\n").unwrap();
        if second_link {
            fs::hard_link(&path, fixture.0.join("other")).unwrap();
        }
        let file = File::open(&path).unwrap();
        if remove {
            fs::remove_file(&path).unwrap();
        }
        let actual = crate::single_link_bytes::single_link_bytes(file);
        if actual != expected {
            failures.push((name, actual, expected));
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
