// codechi:test zit
#![cfg(windows)]

use host::Disk;
use ports::{FileKind, Files};
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn a_hard_link_reads_as_its_four_byte_file() {
    let fixture = Fixture(Disk.make_temp_dir("host-links").unwrap());
    let root = Disk.resolve_dir(&fixture.0).unwrap();
    let folder = root.join("target");
    Disk.make_dir(&folder).unwrap();
    let file = Disk.write_new_file(&folder, "sentinel", b"keep", None).unwrap();
    let hard = root.join("hard");
    Disk.make_link(&file, &hard).unwrap();
    assert_eq!(Disk.read_link_info(&hard).map(|i| (i.kind, i.len)), Ok((FileKind::File, 4)));
    assert_eq!(Disk.read_bytes(&hard).unwrap(), b"keep");
}
