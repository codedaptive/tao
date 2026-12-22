// codechi:test zit
#![cfg(windows)]

use host::Disk;
use ports::{FileError, Files};
use std::fs;
use std::os::windows::fs::OpenOptionsExt;
use std::path::PathBuf;

struct Fixture(PathBuf);

impl Drop for Fixture {
    fn drop(&mut self) {
        let _ = Disk.remove_temp_dir(&self.0);
    }
}

#[test]
fn an_exclusively_held_ancestor_is_folder_unreadable() {
    let fixture = Fixture(Disk.make_temp_dir("host-exclusive").unwrap());
    let root = Disk.resolve_dir(&fixture.0).unwrap();
    let folder = root.join("rules");
    fs::create_dir(&folder).unwrap();
    let path = folder.join("names.yml");
    fs::write(&path, b"id: names\n").unwrap();
    let held = fs::OpenOptions::new()
        .read(true)
        .share_mode(0)
        .custom_flags(host::BACKUP_SEMANTICS)
        .open(&root)
        .unwrap();
    let result = Disk.read_no_follow(&folder, &path);
    drop(held);
    assert_eq!(result, Err(FileError::FolderUnreadable(root)));
}
