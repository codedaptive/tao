// codechi:test zit
use host::Disk;
use ports::{FileError, Files};
use std::fs;
use std::path::PathBuf;

struct Place(PathBuf);

impl Drop for Place {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn remove_temp_dir_cleans_populated_folders_and_failed_writes() {
    for failed_write in [false, true] {
        let dir = Place(Disk.make_temp_dir("host-cleanup").unwrap());
        assert!(Disk.write_new_file(&dir.0, "a.txt", b"a", None).is_ok());
        if failed_write {
            assert_eq!(Disk.write_new_file(&dir.0, "a.txt", b"again", None), Err(FileError::Exists));
        } else {
            assert!(Disk.write_new_file(&dir.0, "b.txt", b"b", None).is_ok());
            let sub = dir.0.join("sub");
            assert_eq!(Disk.make_dir(&sub), Ok(()));
            assert!(Disk.write_new_file(&sub, "c.txt", b"c", None).is_ok());
        }
        assert_eq!(Disk.remove_temp_dir(&dir.0), Ok(()), "failed_write={failed_write}");
        assert!(!dir.0.exists(), "failed_write={failed_write}");
    }
}
