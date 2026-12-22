// codechi:test zit
use crate::open_entry_with::open_entry_with;
use crate::Disk;
use ports::Files;
use std::fs::{self, File};
use std::io;
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn open_entry_with_returns_the_metadata_and_reopen_errors() {
    for (name, metadata, expected) in [
        ("metadata fails", Err(io::Error::other("metadata failed")), "metadata failed"),
        ("reopen fails", Ok((false, 0x400)), "reopen failed"),
    ] {
        let fixture = Fixture(Disk.make_temp_dir("host-open-with").unwrap());
        let path = fixture.0.join("data.bin");
        fs::write(&path, b"data").unwrap();
        let first = File::open(path).unwrap();
        match open_entry_with(first, |_| metadata, || Err(io::Error::other("reopen failed"))) {
            Err(e) => assert_eq!(e.to_string(), expected, "{name}"),
            Ok(_) => panic!("{name}: expected an error"),
        }
    }
}
