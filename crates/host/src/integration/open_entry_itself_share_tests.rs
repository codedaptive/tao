// codechi:test zit
use crate::open_entry_itself::open_entry_itself;
use crate::Disk;
use ports::Files;
use std::fs::{self, File};
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn open_entry_itself_shares_read_and_write_not_delete() {
    let root = Fixture(Disk.make_temp_dir("host-entry-share").unwrap());
    let path = root.0.join("data.bin");
    fs::write(&path, b"a").unwrap();
    let opened = open_entry_itself(&path).unwrap();
    File::options().read(true).open(&path).unwrap();
    File::options().write(true).open(&path).unwrap();
    assert!(fs::remove_file(&path).is_err());
    drop(opened);
    fs::remove_file(&path).unwrap();
}
