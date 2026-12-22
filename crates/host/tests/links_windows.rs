// codechi:test zit
#![cfg(windows)]

use host::Disk;
use ports::{DirEntry, FileError, FileInfo, FileKind, Files};
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn hard_link_and_junction_leave_their_targets_intact() {
    let fixture = Fixture(Disk.make_temp_dir("host-links").unwrap());
    let root = Disk.resolve_dir(&fixture.0).unwrap();
    let folder = root.join("target");
    Disk.make_dir(&folder).unwrap();
    let file = Disk.write_new_file(&folder, "sentinel", b"keep").unwrap();
    let hard = root.join("hard");
    let junction = root.join("junction");

    Disk.make_link(&file, &hard).unwrap();
    assert_eq!(Disk.read_link_info(&hard), Ok(FileInfo { kind: FileKind::File, len: 4 }));
    assert_eq!(Disk.read_bytes(&hard).unwrap(), b"keep");

    Disk.make_link(&folder, &junction).unwrap();
    assert_eq!(Disk.read_link_info(&junction).unwrap().kind, FileKind::Link);
    assert_eq!(Disk.read_info(&junction).unwrap().kind, FileKind::Folder);
    assert_eq!(Disk.list(&junction).unwrap(), [DirEntry { name: "sentinel".into(), kind: FileKind::File }]);

    Disk.remove_entry(&junction).unwrap();
    assert_eq!(Disk.read_link_info(&junction), Err(FileError::NotFound));
    assert_eq!(Disk.read_info(&folder).unwrap().kind, FileKind::Folder);
    assert_eq!(Disk.read_bytes(&file).unwrap(), b"keep");
    Disk.remove_entry(&hard).unwrap();
    assert_eq!(Disk.read_link_info(&hard), Err(FileError::NotFound));
    assert_eq!(Disk.read_bytes(&file).unwrap(), b"keep");
}
